//! Balance continuity & arithmetic verification (FR-66).
//! Never modifies source transactions to force balances to match.

use crate::dedup::NormalizedTxn;
use chrono::NaiveDate;
use ps_domain::MoneyPaise;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementPeriod {
    pub account_id: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub opening_balance: MoneyPaise,
    pub closing_balance: MoneyPaise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BalanceIssueKind {
    OpeningMismatch,
    ClosingMismatch,
    MissingMonthGap,
    UnexplainedCredit,
    UnexplainedDebit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceIssue {
    pub kind: BalanceIssueKind,
    pub account_id: String,
    pub expected_paise: Option<MoneyPaise>,
    pub actual_paise: Option<MoneyPaise>,
    pub difference_paise: Option<MoneyPaise>,
    pub period_note: String,
    pub explanation: String,
}

/// Verify `opening + credits - debits == closing` to the paisa.
pub fn verify_statement_balance(stmt: &StatementPeriod, txns: &[NormalizedTxn]) -> Vec<BalanceIssue> {
    let mut issues = Vec::new();
    let net: i64 = txns
        .iter()
        .filter(|t| t.account_id.as_str() == stmt.account_id)
        .map(|t| t.amount_paise.as_paise())
        .sum();
    let expected_closing = MoneyPaise(stmt.opening_balance.as_paise() + net);

    if expected_closing != stmt.closing_balance {
        let diff = MoneyPaise(stmt.closing_balance.as_paise() - expected_closing.as_paise());
        issues.push(BalanceIssue {
            kind: BalanceIssueKind::ClosingMismatch,
            account_id: stmt.account_id.clone(),
            expected_paise: Some(expected_closing),
            actual_paise: Some(stmt.closing_balance),
            difference_paise: Some(diff),
            period_note: format!("{} to {}", stmt.period_start, stmt.period_end),
            explanation: format!(
                "Expected closing balance {}, statement shows {} (difference {}). Possible missing or altered row.",
                expected_closing.format_inr(),
                stmt.closing_balance.format_inr(),
                diff.format_inr()
            ),
        });
    }
    issues
}

/// Verify continuity across chronologically ordered statements for one account.
pub fn verify_continuity(mut statements: Vec<StatementPeriod>) -> Vec<BalanceIssue> {
    statements.sort_by_key(|s| s.period_start);
    let mut issues = Vec::new();

    for pair in statements.windows(2) {
        let prev = &pair[0];
        let next = &pair[1];
        if prev.account_id != next.account_id {
            continue;
        }
        let gap_days = (next.period_start - prev.period_end).num_days();
        if gap_days > 1 {
            issues.push(BalanceIssue {
                kind: BalanceIssueKind::MissingMonthGap,
                account_id: next.account_id.clone(),
                expected_paise: None,
                actual_paise: None,
                difference_paise: None,
                period_note: format!("{} to {}", prev.period_end, next.period_start),
                explanation: format!(
                    "Gap of {} days between statements ({} to {}). A statement may be missing.",
                    gap_days - 1,
                    prev.period_end,
                    next.period_start
                ),
            });
        }
        if prev.closing_balance != next.opening_balance {
            let diff = MoneyPaise(next.opening_balance.as_paise() - prev.closing_balance.as_paise());
            issues.push(BalanceIssue {
                kind: BalanceIssueKind::OpeningMismatch,
                account_id: next.account_id.clone(),
                expected_paise: Some(prev.closing_balance),
                actual_paise: Some(next.opening_balance),
                difference_paise: Some(diff),
                period_note: format!("{} → {}", prev.period_end, next.period_start),
                explanation: format!(
                    "Next opening balance {} does not match previous closing balance {}.",
                    next.opening_balance.format_inr(),
                    prev.closing_balance.format_inr()
                ),
            });
        }
    }
    issues
}
