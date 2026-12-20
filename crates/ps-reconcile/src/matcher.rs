//! Deterministic cross-account & cross-instrument movement matcher (FR-14, FR-61–FR-63).
//!
//! Original records are NEVER deleted. Matches link paired records so reporting
//! counts each rupee exactly once.

use crate::dedup::NormalizedTxn;
use ps_rules::MatchingThresholds;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchKind {
    OwnTransfer,
    FdInvestment,
    FdInterest,
    FdMaturity,
    SipMutualFund,
    EmiLoan,
    CardBill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchDecision {
    AutoMatched,
    PendingUser,
    ConfirmedByUser,
    RejectedByUser,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchCandidate {
    pub pair_key: String,
    pub left_id: String,
    pub right_id: String,
    pub match_kind: MatchKind,
    pub score_bps: u32,
    pub decision: MatchDecision,
    pub reason: String,
}

pub fn make_pair_key(a: &str, b: &str) -> String {
    if a <= b {
        format!("{a}|{b}")
    } else {
        format!("{b}|{a}")
    }
}

fn infer_match_kind(a: &NormalizedTxn, b: &NormalizedTxn) -> MatchKind {
    let types = [a.account_type.as_str(), b.account_type.as_str()];
    let text = format!("{} {}", a.description, b.description).to_lowercase();

    if types.contains(&"mutual_fund") || text.contains("sip") {
        return MatchKind::SipMutualFund;
    }
    if types.contains(&"loan") || text.contains("emi") {
        return MatchKind::EmiLoan;
    }
    if types.contains(&"credit_card") || text.contains("card bill") || text.contains("cc bill") {
        return MatchKind::CardBill;
    }
    if types.contains(&"fd") || text.contains("fd ") || text.contains("fixed deposit") {
        if text.contains("interest") || text.contains("int ") {
            return MatchKind::FdInterest;
        }
        if text.contains("maturity") || text.contains("mat ") {
            return MatchKind::FdMaturity;
        }
        return MatchKind::FdInvestment;
    }
    MatchKind::OwnTransfer
}

/// Find candidate matches across distinct accounts without mutating original records.
/// Remembers user decisions (`confirmed` or `rejected`) keyed by `pair_key`.
pub fn find_matches(
    txns: &[NormalizedTxn],
    thresholds: &MatchingThresholds,
    remembered_decisions: &HashMap<String, MatchDecision>,
) -> Vec<MatchCandidate> {
    let window = thresholds.transfer_window_days as i64;
    let mut results = Vec::new();

    for i in 0..txns.len() {
        for j in (i + 1)..txns.len() {
            let a = &txns[i];
            let b = &txns[j];

            // Must be different accounts.
            if a.account_id == b.account_id {
                continue;
            }
            // Must be exact opposite signed amounts (to the paisa!).
            if a.amount_paise.as_paise() == 0
                || a.amount_paise.as_paise() != -b.amount_paise.as_paise()
            {
                continue;
            }
            let day_diff = (a.txn_date - b.txn_date).num_days().abs();
            if day_diff > window {
                continue;
            }

            let mut score: u32 = 4500; // Exact amount + opposite direction
            let mut reasons = vec!["exact amount, opposite sign".to_string()];

            if day_diff == 0 {
                score += 2500;
                reasons.push("same day".into());
            } else if day_diff == 1 {
                score += 2000;
                reasons.push("1 day apart".into());
            } else {
                score += 1200;
                reasons.push(format!("{day_diff} days apart"));
            }

            if let (Some(ra), Some(rb)) = (&a.reference_no, &b.reference_no) {
                if !ra.is_empty() && ra.eq_ignore_ascii_case(rb) {
                    score += 2000;
                    reasons.push(format!("shared reference {ra}"));
                }
            }

            let text_a = a.description.to_lowercase();
            let text_b = b.description.to_lowercase();
            let inst_match = (!a.institution.is_empty() && text_b.contains(&a.institution.to_lowercase()))
                || (!b.institution.is_empty() && text_a.contains(&b.institution.to_lowercase()));
            let kw_match = ["transfer", "sip", "emi", "fd", "card", "interest", "maturity", "neft", "imps"]
                .iter()
                .any(|kw| text_a.contains(kw) || text_b.contains(kw));
            if inst_match || kw_match {
                score += 1000;
                reasons.push("matching institution or movement keyword".into());
            }

            let pair_key = make_pair_key(&a.id, &b.id);
            let decision = if let Some(&remembered) = remembered_decisions.get(&pair_key) {
                remembered
            } else if score >= thresholds.auto_match_score_bps {
                MatchDecision::AutoMatched
            } else if score >= thresholds.ask_match_score_bps {
                MatchDecision::PendingUser
            } else {
                continue;
            };

            results.push(MatchCandidate {
                pair_key,
                left_id: a.id.clone(),
                right_id: b.id.clone(),
                match_kind: infer_match_kind(a, b),
                score_bps: score.min(10_000),
                decision,
                reason: reasons.join("; "),
            });
        }
    }

    results
}

/// Compute net external income and spending excluding confirmed/auto-matched own movements.
pub fn net_income_and_spending(
    txns: &[NormalizedTxn],
    matches: &[MatchCandidate],
) -> (ps_domain::MoneyPaise, ps_domain::MoneyPaise) {
    use std::collections::HashSet;
    let mut excluded: HashSet<&str> = HashSet::new();
    for m in matches {
        if matches!(m.decision, MatchDecision::AutoMatched | MatchDecision::ConfirmedByUser) {
            excluded.insert(m.left_id.as_str());
            excluded.insert(m.right_id.as_str());
        }
    }
    let mut income = 0i64;
    let mut spending = 0i64;
    for t in txns {
        if excluded.contains(t.id.as_str()) {
            continue;
        }
        let p = t.amount_paise.as_paise();
        if p > 0 {
            income += p;
        } else {
            spending += p.abs();
        }
    }
    (ps_domain::MoneyPaise(income), ps_domain::MoneyPaise(spending))
}
