//! Phase 10 Later-Release Financial Capabilities (FR-9, FR-72–FR-75).
//!
//! Zero external AI, zero cloud dependencies, exact arithmetic, honest labels.

use crate::calendar::{ReminderItem, ReminderType};
use crate::kpi::LedgerEntry;
use chrono::NaiveDate;
use ps_domain::{MoneyPaise, RecordKind};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// 1. Quick Cash Entry (FR-9)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickCashEntry {
    pub id: String,
    pub entry_date: NaiveDate,
    pub is_income: bool,
    pub amount_paise: MoneyPaise,
    pub category: String,
    pub note: Option<String>,
    pub captured_via_voice: bool,
    pub record_kind: RecordKind,
}

impl QuickCashEntry {
    pub fn new(
        id: impl Into<String>,
        entry_date: NaiveDate,
        is_income: bool,
        positive_amount: MoneyPaise,
        category: impl Into<String>,
        note: Option<String>,
        captured_via_voice: bool,
    ) -> Self {
        let abs = MoneyPaise(positive_amount.as_paise().abs());
        Self {
            id: id.into(),
            entry_date,
            is_income,
            amount_paise: abs,
            category: category.into(),
            note,
            captured_via_voice,
            // Always tagged as manual user entry — never mixed with statement rows silently.
            record_kind: RecordKind::EnteredByYou,
        }
    }

    pub fn to_ledger_entry(&self) -> LedgerEntry {
        let signed = if self.is_income {
            self.amount_paise
        } else {
            MoneyPaise(-self.amount_paise.as_paise())
        };
        LedgerEntry {
            id: self.id.clone(),
            txn_date: self.entry_date,
            amount_paise: signed,
            category: self.category.clone(),
            is_transfer_excluded: false,
            record_kind: RecordKind::EnteredByYou,
            source_doc: "entered by you".into(),
        }
    }
}

// ---------------------------------------------------------------------------
// 2. Unusual Activity Flags (FR-72) — ALWAYS "item to verify", NEVER fraud
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnusualThresholds {
    pub large_withdrawal_paise: MoneyPaise,
    pub spending_spike_pct: i64,
    pub duplicate_window_days: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnusualKind {
    LargeWithdrawal,
    SpendingSpike,
    DuplicateLookingPayment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyFlag {
    pub kind: UnusualKind,
    pub label: &'static str, // Always "item to verify"
    pub amount_paise: Option<MoneyPaise>,
    pub message: String,
    pub related_ids: Vec<String>,
}

pub fn detect_unusual_activity(
    txns: &[LedgerEntry],
    prior_month_spending: Option<MoneyPaise>,
    thresholds: &UnusualThresholds,
) -> Vec<VerifyFlag> {
    let mut flags = Vec::new();
    let mut total_spend = 0i64;
    let mut seen_debits: HashMap<(String, i64), Vec<&LedgerEntry>> = HashMap::new();

    for t in txns {
        if t.is_transfer_excluded || t.amount_paise.as_paise() >= 0 {
            continue;
        }
        let abs = t.amount_paise.as_paise().abs();
        total_spend += abs;

        if abs >= thresholds.large_withdrawal_paise.as_paise() {
            flags.push(VerifyFlag {
                kind: UnusualKind::LargeWithdrawal,
                label: "item to verify",
                amount_paise: Some(MoneyPaise(abs)),
                message: format!(
                    "Item to verify: large withdrawal of {} recorded in {}.",
                    MoneyPaise(abs).format_inr(),
                    t.source_doc
                ),
                related_ids: vec![t.id.clone()],
            });
        }

        let bucket = seen_debits
            .entry((t.category.to_lowercase(), abs))
            .or_default();
        if let Some(prev) = bucket.iter().find(|p| (t.txn_date - p.txn_date).num_days().abs() <= thresholds.duplicate_window_days) {
            flags.push(VerifyFlag {
                kind: UnusualKind::DuplicateLookingPayment,
                label: "item to verify",
                amount_paise: Some(MoneyPaise(abs)),
                message: format!(
                    "Item to verify: similar {} payment of {} seen close together.",
                    t.category,
                    MoneyPaise(abs).format_inr()
                ),
                related_ids: vec![prev.id.clone(), t.id.clone()],
            });
        }
        bucket.push(t);
    }

    if let Some(prev) = prior_month_spending {
        if prev.as_paise() > 0 {
            let pct_increase = ((total_spend - prev.as_paise()) * 100) / prev.as_paise();
            if pct_increase >= thresholds.spending_spike_pct {
                flags.push(VerifyFlag {
                    kind: UnusualKind::SpendingSpike,
                    label: "item to verify",
                    amount_paise: Some(MoneyPaise(total_spend)),
                    message: format!(
                        "Item to verify: recorded spending ({}) is {}% higher than prior month ({}).",
                        MoneyPaise(total_spend).format_inr(),
                        pct_increase,
                        prev.format_inr()
                    ),
                    related_ids: vec![],
                });
            }
        }
    }

    flags
}

// ---------------------------------------------------------------------------
// 3. Missing Expected Income (FR-73)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingIncomeFlag {
    pub reminder_id: String,
    pub title: String,
    pub expected_date: NaiveDate,
    pub expected_amount: Option<MoneyPaise>,
    pub message: String,
}

pub fn find_missing_expected_income(
    reminders: &[ReminderItem],
    txns: &[LedgerEntry],
    window_days: i64,
) -> Vec<MissingIncomeFlag> {
    let mut out = Vec::new();
    for r in reminders {
        if !matches!(
            r.reminder_type,
            ReminderType::ExpectedPension | ReminderType::ExpectedInterest | ReminderType::OtherIncome
        ) {
            continue;
        }
        let expected_amt = r.amount_paise.map(|m| m.as_paise());
        let found = txns.iter().any(|t| {
            t.amount_paise.as_paise() > 0
                && (t.txn_date - r.due_date).num_days().abs() <= window_days
                && match expected_amt {
                    None => true,
                    Some(ea) => (t.amount_paise.as_paise() - ea).abs() <= ea / 20, // ±5% match
                }
        });
        if !found {
            out.push(MissingIncomeFlag {
                reminder_id: r.id.clone(),
                title: r.title.clone(),
                expected_date: r.due_date,
                expected_amount: r.amount_paise,
                message: format!(
                    "Item to verify: expected credit '{}' near {} was not found in uploaded records (not proof that it was missed).",
                    r.title, r.due_date
                ),
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 4. Retirement Cash-Flow Planner (FR-74) — ALWAYS labelled Estimate
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetirementAssumptions {
    pub monthly_income_paise: MoneyPaise,
    pub monthly_expense_paise: MoneyPaise,
    pub years: u32,
    /// Annual inflation in basis points (e.g. 600 = 6.00%).
    pub annual_inflation_bps: i64,
    /// Annual income escalation in basis points (e.g. 300 = 3.00%).
    pub annual_income_growth_bps: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearProjection {
    pub year_index: u32,
    pub monthly_income_paise: MoneyPaise,
    pub monthly_expense_paise: MoneyPaise,
    pub monthly_surplus_paise: MoneyPaise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetirementPlanEstimate {
    pub record_kind: RecordKind,
    pub disclaimer: &'static str,
    pub assumptions: RetirementAssumptions,
    pub projections: Vec<YearProjection>,
}

pub fn project_retirement_cashflow(assumptions: RetirementAssumptions) -> RetirementPlanEstimate {
    let mut income = assumptions.monthly_income_paise.as_paise();
    let mut expense = assumptions.monthly_expense_paise.as_paise();
    let mut projections = Vec::new();

    for yr in 1..=assumptions.years {
        projections.push(YearProjection {
            year_index: yr,
            monthly_income_paise: MoneyPaise(income),
            monthly_expense_paise: MoneyPaise(expense),
            monthly_surplus_paise: MoneyPaise(income - expense),
        });
        income = income + (income * assumptions.annual_income_growth_bps) / 10_000;
        expense = expense + (expense * assumptions.annual_inflation_bps) / 10_000;
    }

    RetirementPlanEstimate {
        record_kind: RecordKind::Estimate,
        disclaimer: "Estimate only — not investment advice or a guaranteed forecast.",
        assumptions,
        projections,
    }
}

// ---------------------------------------------------------------------------
// 5. Family Emergency Summary (FR-75) — Owner-selected fields only
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmergencySummarySelection {
    pub include_institutions: bool,
    pub include_masked_accounts: bool,
    pub include_fd_refs: bool,
    pub include_obligations: bool,
    pub include_nominees: bool,
    pub include_emergency_contacts: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmergencySummaryData {
    pub institutions: Vec<String>,
    pub masked_accounts: Vec<String>,
    pub fd_references: Vec<String>,
    pub obligations: Vec<String>,
    pub nominees: Vec<String>,
    pub emergency_contacts: Vec<String>,
}

pub fn filter_emergency_summary(
    full: &EmergencySummaryData,
    sel: &EmergencySummarySelection,
) -> EmergencySummaryData {
    EmergencySummaryData {
        institutions: if sel.include_institutions { full.institutions.clone() } else { vec![] },
        masked_accounts: if sel.include_masked_accounts { full.masked_accounts.clone() } else { vec![] },
        fd_references: if sel.include_fd_refs { full.fd_references.clone() } else { vec![] },
        obligations: if sel.include_obligations { full.obligations.clone() } else { vec![] },
        nominees: if sel.include_nominees { full.nominees.clone() } else { vec![] },
        emergency_contacts: if sel.include_emergency_contacts { full.emergency_contacts.clone() } else { vec![] },
    }
}
