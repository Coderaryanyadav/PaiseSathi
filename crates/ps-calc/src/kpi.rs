//! Predefined KPI calculations (FR-27) using exact integer paise (`i64`).
//! Never mixes `Estimate` records into statement-backed totals (FR-71).

use chrono::NaiveDate;
use ps_domain::{AccountType, MoneyPaise, RecordKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSnapshot {
    pub id: String,
    pub display_name: String,
    pub institution: String,
    pub last4: String,
    pub account_type: AccountType,
    pub latest_value: MoneyPaise,
    pub invested_value: Option<MoneyPaise>,
    pub as_of_date: NaiveDate,
    pub record_kind: RecordKind,
    pub source_doc: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: String,
    pub txn_date: NaiveDate,
    pub amount_paise: MoneyPaise,
    pub category: String,
    pub is_transfer_excluded: bool,
    pub record_kind: RecordKind,
    pub source_doc: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KpiValue {
    pub key: &'static str,
    pub label: &'static str,
    pub amount_paise: Option<MoneyPaise>,
    pub count: Option<usize>,
    pub secondary_paise: Option<MoneyPaise>,
    pub as_of_date: Option<NaiveDate>,
    pub formula: &'static str,
    pub coverage_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PredefinedKpis {
    pub net_worth: KpiValue,
    pub money_in_bank: KpiValue,
    pub fds_running_and_maturing_90d: KpiValue,
    pub fd_interest_vs_expected: KpiValue,
    pub investments_value_and_gain: KpiValue,
    pub income_vs_spending: KpiValue,
    pub spending_by_category: BTreeMap<String, MoneyPaise>,
    pub medical_spending: MoneyPaise,
    pub interest_income_and_tds: KpiValue,
    pub owed_loans_and_cards: KpiValue,
    pub due_next_30_days: KpiValue,
    pub data_up_to_date: KpiValue,
    pub items_to_look_at: KpiValue,
}

pub fn is_liability(t: AccountType) -> bool {
    matches!(t, AccountType::Loan | AccountType::CreditCard)
}

pub fn is_bank(t: AccountType) -> bool {
    matches!(t, AccountType::Savings | AccountType::Current)
}

pub fn is_investment(t: AccountType) -> bool {
    matches!(
        t,
        AccountType::MutualFund
            | AccountType::Shares
            | AccountType::Nps
            | AccountType::Gold
            | AccountType::PpfSukanya
            | AccountType::Epf
            | AccountType::Bond
            | AccountType::PostOffice
    )
}

pub struct KpiInput<'a> {
    pub today: NaiveDate,
    pub stale_days: i64,
    pub accounts: &'a [AccountSnapshot],
    pub period_txns: &'a [LedgerEntry],
    pub fds_maturing_90d_paise: MoneyPaise,
    pub fd_interest_received: MoneyPaise,
    pub fd_interest_expected: MoneyPaise,
    pub fy_interest_income: MoneyPaise,
    pub fy_tds_deducted: MoneyPaise,
    pub due_30d_count: usize,
    pub due_30d_amount: MoneyPaise,
    pub open_health_items: usize,
}

/// Deterministically compute all 12 predefined KPIs to the exact paisa.
pub fn compute_predefined_kpis(inp: &KpiInput<'_>) -> PredefinedKpis {
    let mut assets: i64 = 0;
    let mut liabilities: i64 = 0;
    let mut bank_total: i64 = 0;
    let mut fd_total: i64 = 0;
    let mut inv_value: i64 = 0;
    let mut inv_cost: i64 = 0;
    let mut fresh_count = 0usize;
    let mut latest_as_of: Option<NaiveDate> = None;

    for acct in inp.accounts {
        // Never mix estimates into statement/manual totals (FR-71).
        if acct.record_kind == RecordKind::Estimate {
            continue;
        }
        let v = acct.latest_value.as_paise();
        if is_liability(acct.account_type) {
            liabilities += v.abs();
        } else {
            assets += v;
        }
        if is_bank(acct.account_type) {
            bank_total += v;
        } else if matches!(acct.account_type, AccountType::Fd | AccountType::Rd) {
            fd_total += v;
        } else if is_investment(acct.account_type) {
            inv_value += v;
            if let Some(cost) = acct.invested_value {
                inv_cost += cost.as_paise();
            }
        }
        if (inp.today - acct.as_of_date).num_days() <= inp.stale_days {
            fresh_count += 1;
        }
        latest_as_of = Some(match latest_as_of {
            None => acct.as_of_date,
            Some(prev) => prev.max(acct.as_of_date),
        });
    }

    let total_accounts = inp.accounts.len();
    let coverage = format!("{fresh_count} of {total_accounts} accounts up to date");

    let mut income: i64 = 0;
    let mut spending: i64 = 0;
    let mut by_cat: BTreeMap<String, MoneyPaise> = BTreeMap::new();
    let mut medical: i64 = 0;

    for t in inp.period_txns {
        if t.is_transfer_excluded || t.record_kind == RecordKind::Estimate {
            continue;
        }
        let p = t.amount_paise.as_paise();
        if p > 0 {
            income += p;
        } else {
            let abs = p.abs();
            spending += abs;
            let entry = by_cat.entry(t.category.clone()).or_insert(MoneyPaise::ZERO);
            *entry = MoneyPaise(entry.as_paise() + abs);
            if t.category.eq_ignore_ascii_case("medical") {
                medical += abs;
            }
        }
    }

    let inv_gain = inv_value - inv_cost;

    PredefinedKpis {
        net_worth: KpiValue {
            key: "net_worth",
            label: "Net worth",
            amount_paise: Some(MoneyPaise(assets - liabilities)),
            count: None,
            secondary_paise: None,
            as_of_date: latest_as_of,
            formula: "Sum(asset accounts) - Sum(loan & card liabilities), excluding estimates",
            coverage_note: coverage.clone(),
        },
        money_in_bank: KpiValue {
            key: "money_in_bank",
            label: "Money in bank",
            amount_paise: Some(MoneyPaise(bank_total)),
            count: None,
            secondary_paise: None,
            as_of_date: latest_as_of,
            formula: "Sum(latest savings + current account balances)",
            coverage_note: coverage.clone(),
        },
        fds_running_and_maturing_90d: KpiValue {
            key: "fds_running_90d",
            label: "FDs running and maturing soon",
            amount_paise: Some(MoneyPaise(fd_total)),
            count: None,
            secondary_paise: Some(inp.fds_maturing_90d_paise),
            as_of_date: latest_as_of,
            formula: "Principal running; maturity amount due within 90 days",
            coverage_note: coverage.clone(),
        },
        fd_interest_vs_expected: KpiValue {
            key: "fd_interest_gap",
            label: "FD interest received vs expected",
            amount_paise: Some(inp.fd_interest_received),
            count: None,
            secondary_paise: Some(MoneyPaise(
                inp.fd_interest_received.as_paise() - inp.fd_interest_expected.as_paise(),
            )),
            as_of_date: latest_as_of,
            formula: "Received FD interest - Expected FD interest",
            coverage_note: coverage.clone(),
        },
        investments_value_and_gain: KpiValue {
            key: "investments_value_gain",
            label: "Investments value and gain",
            amount_paise: Some(MoneyPaise(inv_value)),
            count: None,
            secondary_paise: Some(MoneyPaise(inv_gain)),
            as_of_date: latest_as_of,
            formula: "Latest value across funds/shares/PPF/EPF/NPS/bonds/gold; gain = value - cost",
            coverage_note: coverage.clone(),
        },
        income_vs_spending: KpiValue {
            key: "income_vs_spending",
            label: "Income vs spending",
            amount_paise: Some(MoneyPaise(income)),
            count: None,
            secondary_paise: Some(MoneyPaise(spending)),
            as_of_date: latest_as_of,
            formula: "Credits - Debits excluding own-account transfers and estimates",
            coverage_note: coverage.clone(),
        },
        spending_by_category: by_cat,
        medical_spending: MoneyPaise(medical),
        interest_income_and_tds: KpiValue {
            key: "interest_and_tds",
            label: "Interest income and TDS",
            amount_paise: Some(inp.fy_interest_income),
            count: None,
            secondary_paise: Some(inp.fy_tds_deducted),
            as_of_date: latest_as_of,
            formula: "Total interest earned and TDS deducted for the financial year",
            coverage_note: coverage.clone(),
        },
        owed_loans_and_cards: KpiValue {
            key: "owed_loans_cards",
            label: "Owed on loans and cards",
            amount_paise: Some(MoneyPaise(liabilities)),
            count: None,
            secondary_paise: None,
            as_of_date: latest_as_of,
            formula: "Sum(outstanding loan + credit card balances)",
            coverage_note: coverage.clone(),
        },
        due_next_30_days: KpiValue {
            key: "due_30d",
            label: "Due in next 30 days",
            amount_paise: Some(inp.due_30d_amount),
            count: Some(inp.due_30d_count),
            secondary_paise: None,
            as_of_date: Some(inp.today),
            formula: "Count and sum of open calendar obligations due within 30 days",
            coverage_note: coverage.clone(),
        },
        data_up_to_date: KpiValue {
            key: "data_freshness",
            label: "Data up to date",
            amount_paise: None,
            count: Some(fresh_count),
            secondary_paise: None,
            as_of_date: Some(inp.today),
            formula: "Accounts updated within stale_days limit out of total accounts",
            coverage_note: coverage.clone(),
        },
        items_to_look_at: KpiValue {
            key: "items_to_look_at",
            label: "Items to look at",
            amount_paise: None,
            count: Some(inp.open_health_items),
            secondary_paise: None,
            as_of_date: Some(inp.today),
            formula: "Count of open verification items in Financial Health Centre",
            coverage_note: coverage,
        },
    }
}
