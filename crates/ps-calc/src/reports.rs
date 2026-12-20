//! Reports, custom KPIs, and saved custom queries (FR-23, FR-26, FR-28, FR-35).

use crate::kpi::{LedgerEntry, PredefinedKpis};
use ps_domain::{MoneyPaise, RecordKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportPeriodKind {
    Monthly,
    Quarterly,
    Yearly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeriodReport {
    pub title: String,
    pub period_kind: ReportPeriodKind,
    pub period_label: String,
    pub coverage_note: String,
    pub includes_estimates: bool,
    pub net_worth_paise: MoneyPaise,
    pub income_paise: MoneyPaise,
    pub spending_paise: MoneyPaise,
    pub savings_paise: MoneyPaise,
    pub interest_income_paise: MoneyPaise,
    pub tds_paise: MoneyPaise,
}

pub fn build_period_report(
    period_kind: ReportPeriodKind,
    period_label: &str,
    kpis: &PredefinedKpis,
) -> PeriodReport {
    let inc = kpis.income_vs_spending.amount_paise.unwrap_or(MoneyPaise::ZERO);
    let spd = kpis.income_vs_spending.secondary_paise.unwrap_or(MoneyPaise::ZERO);
    PeriodReport {
        title: format!("Paisa Saathi — {period_label} Consolidation Report"),
        period_kind,
        period_label: period_label.to_string(),
        coverage_note: kpis.data_up_to_date.coverage_note.clone(),
        includes_estimates: false,
        net_worth_paise: kpis.net_worth.amount_paise.unwrap_or(MoneyPaise::ZERO),
        income_paise: inc,
        spending_paise: spd,
        savings_paise: MoneyPaise(inc.as_paise() - spd.as_paise()),
        interest_income_paise: kpis.interest_income_and_tds.amount_paise.unwrap_or(MoneyPaise::ZERO),
        tds_paise: kpis.interest_income_and_tds.secondary_paise.unwrap_or(MoneyPaise::ZERO),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomKpiDef {
    pub id: String,
    pub name: String,
    pub category_filter: Option<String>,
}

/// Evaluate a user-defined KPI strictly from saved non-estimate, non-transfer ledger rows.
pub fn evaluate_custom_kpi(def: &CustomKpiDef, txns: &[LedgerEntry]) -> MoneyPaise {
    let sum: i64 = txns
        .iter()
        .filter(|t| !t.is_transfer_excluded && t.record_kind != RecordKind::Estimate)
        .filter(|t| match &def.category_filter {
            None => true,
            Some(cat) => t.category.eq_ignore_ascii_case(cat),
        })
        .map(|t| t.amount_paise.as_paise().abs())
        .sum();
    MoneyPaise(sum)
}
