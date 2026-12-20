//! Financial Calendar and reminder lifecycle with undo support (FR-29–FR-31).

use chrono::NaiveDate;
use ps_domain::MoneyPaise;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderType {
    FdMaturity,
    InsurancePremium,
    LoanEmi,
    CreditCardDue,
    Sip,
    ExpectedPension,
    ExpectedInterest,
    OtherIncome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderStatus {
    Open,
    Done,
    Dismissed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderItem {
    pub id: String,
    pub reminder_type: ReminderType,
    pub title: String,
    pub due_date: NaiveDate,
    pub amount_paise: Option<MoneyPaise>,
    pub recurrence: Option<String>, // "monthly" | "quarterly" | "yearly"
    pub source_label: String,       // document filename or "entered by you"
    pub status: ReminderStatus,
    pub previous_status: Option<ReminderStatus>,
}

impl ReminderItem {
    pub fn mark_done(&mut self) {
        self.previous_status = Some(self.status);
        self.status = ReminderStatus::Done;
    }

    pub fn dismiss(&mut self) {
        self.previous_status = Some(self.status);
        self.status = ReminderStatus::Dismissed;
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.previous_status.take() {
            self.status = prev;
            true
        } else {
            false
        }
    }
}

/// Filter open reminders falling inside `[today, today + window_days]` sorted by due date.
pub fn upcoming_reminders(items: &[ReminderItem], today: NaiveDate, window_days: i64) -> Vec<ReminderItem> {
    let mut out: Vec<ReminderItem> = items
        .iter()
        .filter(|r| {
            r.status == ReminderStatus::Open
                && r.due_date >= today
                && (r.due_date - today).num_days() <= window_days
        })
        .cloned()
        .collect();
    out.sort_by_key(|r| r.due_date);
    out
}
