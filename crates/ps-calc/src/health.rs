//! Financial Health Centre items (`item to verify`, never labelled fraud) (UX-4, FR-21).

use ps_domain::MoneyPaise;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthAction {
    Review,
    Confirm,
    Correct,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Open,
    Confirmed,
    Corrected,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthItem {
    pub id: String,
    pub priority: u8, // 1 = highest
    pub title: String,
    pub explanation: String,
    pub amount_paise: Option<MoneyPaise>,
    pub source_label: String,
    pub related_ids: Vec<String>,
    pub next_action: HealthAction,
    pub status: HealthStatus,
}

impl HealthItem {
    pub fn apply_action(&mut self, action: HealthAction) {
        self.status = match action {
            HealthAction::Review => HealthStatus::Open,
            HealthAction::Confirm => HealthStatus::Confirmed,
            HealthAction::Correct => HealthStatus::Corrected,
            HealthAction::Ignore => HealthStatus::Ignored,
        };
    }
}
