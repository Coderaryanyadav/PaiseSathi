//! Deterministic template-based Monthly Money Story (FR-25).
//! ZERO LLM / AI involvement — every sentence links to an exact verified figure.

use crate::kpi::PredefinedKpis;
use ps_domain::MoneyPaise;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StorySentence {
    pub text: String,
    pub linked_kpi_key: &'static str,
    pub linked_amount: Option<MoneyPaise>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthlyMoneyStory {
    pub month_label: String,
    pub coverage_note: String,
    pub sentences: Vec<StorySentence>,
}

pub fn build_monthly_money_story(
    month_label: &str,
    kpis: &PredefinedKpis,
    prev_month_spending: Option<MoneyPaise>,
    fd_interest_this_month: MoneyPaise,
) -> MonthlyMoneyStory {
    let received = kpis.income_vs_spending.amount_paise.unwrap_or(MoneyPaise::ZERO);
    let spent = kpis.income_vs_spending.secondary_paise.unwrap_or(MoneyPaise::ZERO);
    let savings = MoneyPaise(received.as_paise() - spent.as_paise());

    let mut sentences = vec![
        StorySentence {
            text: format!(
                "In {month_label}, you received {} and spent {} (own transfers excluded).",
                received.format_inr(),
                spent.format_inr()
            ),
            linked_kpi_key: "income_vs_spending",
            linked_amount: Some(received),
        },
        StorySentence {
            text: if savings.as_paise() >= 0 {
                format!("Your recorded savings for the month were {}.", savings.format_inr())
            } else {
                format!(
                    "Your recorded shortfall for the month was {}.",
                    MoneyPaise(savings.as_paise().abs()).format_inr()
                )
            },
            linked_kpi_key: "income_vs_spending",
            linked_amount: Some(savings),
        },
    ];

    if let Some((top_cat, top_amt)) = kpis.spending_by_category.iter().max_by_key(|(_, v)| v.as_paise()) {
        sentences.push(StorySentence {
            text: format!("Your largest spending category was {top_cat} at {}.", top_amt.format_inr()),
            linked_kpi_key: "spending_by_category",
            linked_amount: Some(*top_amt),
        });
    }

    if kpis.medical_spending.as_paise() > 0 {
        sentences.push(StorySentence {
            text: format!("Medical spending recorded this month: {}.", kpis.medical_spending.format_inr()),
            linked_kpi_key: "medical_spending",
            linked_amount: Some(kpis.medical_spending),
        });
    }

    if fd_interest_this_month.as_paise() > 0 {
        sentences.push(StorySentence {
            text: format!("FD interest recorded this month: {}.", fd_interest_this_month.format_inr()),
            linked_kpi_key: "fd_interest_gap",
            linked_amount: Some(fd_interest_this_month),
        });
    }

    if let Some(prev) = prev_month_spending {
        let delta = spent.as_paise() - prev.as_paise();
        let text = if delta > 0 {
            format!(
                "Spending was {} higher than the previous month.",
                MoneyPaise(delta).format_inr()
            )
        } else if delta < 0 {
            format!(
                "Spending was {} lower than the previous month.",
                MoneyPaise(delta.abs()).format_inr()
            )
        } else {
            "Spending matched the previous month.".into()
        };
        sentences.push(StorySentence {
            text,
            linked_kpi_key: "income_vs_spending",
            linked_amount: Some(MoneyPaise(delta)),
        });
    }

    MonthlyMoneyStory {
        month_label: month_label.to_string(),
        coverage_note: kpis.data_up_to_date.coverage_note.clone(),
        sentences,
    }
}
