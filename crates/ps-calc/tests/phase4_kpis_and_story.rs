//! Independent hand-calculated verification tests for all 12 KPIs,
//! Financial Calendar (30/60/90d + undo), Monthly Money Story, and Health Centre.

use chrono::NaiveDate;
use ps_calc::calendar::{upcoming_reminders, ReminderItem, ReminderStatus, ReminderType};
use ps_calc::health::{HealthAction, HealthItem, HealthStatus};
use ps_calc::kpi::{compute_predefined_kpis, AccountSnapshot, KpiInput, LedgerEntry};
use ps_calc::money_story::build_monthly_money_story;
use ps_domain::{AccountType, MoneyPaise, RecordKind};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn verifies_all_12_kpis_and_money_story_against_hand_calculations() {
    let today = d(2025, 5, 1);
    let accounts = vec![
        AccountSnapshot {
            id: "a1".into(), display_name: "SBI Savings".into(), institution: "SBI".into(), last4: "1111".into(),
            account_type: AccountType::Savings, latest_value: MoneyPaise(5_000_000), invested_value: None,
            as_of_date: d(2025, 4, 30), record_kind: RecordKind::Statement, source_doc: "sbi_apr.pdf".into(),
        },
        AccountSnapshot {
            id: "a2".into(), display_name: "HDFC FD".into(), institution: "HDFC".into(), last4: "2222".into(),
            account_type: AccountType::Fd, latest_value: MoneyPaise(20_000_000), invested_value: None,
            as_of_date: d(2025, 2, 1), // 89 days old → STALE (>45d)
            record_kind: RecordKind::Statement, source_doc: "hdfc_fd.pdf".into(),
        },
        AccountSnapshot {
            id: "a3".into(), display_name: "Index Fund".into(), institution: "CAMS".into(), last4: "3333".into(),
            account_type: AccountType::MutualFund, latest_value: MoneyPaise(15_000_000),
            invested_value: Some(MoneyPaise(12_000_000)),
            as_of_date: d(2025, 4, 28), record_kind: RecordKind::Statement, source_doc: "cams_apr.pdf".into(),
        },
        AccountSnapshot {
            id: "a4".into(), display_name: "Credit Card".into(), institution: "ICICI".into(), last4: "4444".into(),
            account_type: AccountType::CreditCard, latest_value: MoneyPaise(2_000_000), invested_value: None,
            as_of_date: d(2025, 4, 25), record_kind: RecordKind::Statement, source_doc: "icici_cc.pdf".into(),
        },
        // Estimate record — MUST be excluded from statement-backed Net Worth!
        AccountSnapshot {
            id: "a5".into(), display_name: "Estimated Gold".into(), institution: "Manual".into(), last4: "0000".into(),
            account_type: AccountType::Gold, latest_value: MoneyPaise(9_999_900), invested_value: None,
            as_of_date: d(2025, 4, 25), record_kind: RecordKind::Estimate, source_doc: "estimate".into(),
        },
    ];

    let txns = vec![
        LedgerEntry { id: "t1".into(), txn_date: d(2025, 4, 1), amount_paise: MoneyPaise(6_000_000), category: "pension".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi_apr.pdf".into() },
        LedgerEntry { id: "t2".into(), txn_date: d(2025, 4, 5), amount_paise: MoneyPaise(-1_000_000), category: "transfer".into(), is_transfer_excluded: true, record_kind: RecordKind::Statement, source_doc: "sbi_apr.pdf".into() },
        LedgerEntry { id: "t3".into(), txn_date: d(2025, 4, 10), amount_paise: MoneyPaise(-1_500_000), category: "grocery".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi_apr.pdf".into() },
        LedgerEntry { id: "t4".into(), txn_date: d(2025, 4, 15), amount_paise: MoneyPaise(-500_000), category: "medical".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi_apr.pdf".into() },
    ];

    let kpis = compute_predefined_kpis(&KpiInput {
        today,
        stale_days: 45,
        accounts: &accounts,
        period_txns: &txns,
        fds_maturing_90d_paise: MoneyPaise(10_000_000),
        fd_interest_received: MoneyPaise(680_000),
        fd_interest_expected: MoneyPaise(700_000),
        fy_interest_income: MoneyPaise(1_200_000),
        fy_tds_deducted: MoneyPaise(120_000),
        due_30d_count: 2,
        due_30d_amount: MoneyPaise(2_500_000),
        open_health_items: 1,
    });

    // Hand calculation:
    // Assets (excl. estimate) = 50,000 + 200,000 + 150,000 = 400,000
    // Liabilities = 20,000 → Net worth = 380,000 (38,000,000 paise)
    assert_eq!(kpis.net_worth.amount_paise, Some(MoneyPaise(38_000_000)));
    assert_eq!(kpis.money_in_bank.amount_paise, Some(MoneyPaise(5_000_000)));
    assert_eq!(kpis.fds_running_and_maturing_90d.amount_paise, Some(MoneyPaise(20_000_000)));
    assert_eq!(kpis.fds_running_and_maturing_90d.secondary_paise, Some(MoneyPaise(10_000_000)));
    assert_eq!(kpis.fd_interest_vs_expected.secondary_paise, Some(MoneyPaise(-20_000))); // -₹200 gap
    assert_eq!(kpis.investments_value_and_gain.amount_paise, Some(MoneyPaise(15_000_000)));
    assert_eq!(kpis.investments_value_and_gain.secondary_paise, Some(MoneyPaise(3_000_000))); // +₹30,000 gain
    // Income = 60,000; Spending (transfer excluded!) = 15,000 + 5,000 = 20,000
    assert_eq!(kpis.income_vs_spending.amount_paise, Some(MoneyPaise(6_000_000)));
    assert_eq!(kpis.income_vs_spending.secondary_paise, Some(MoneyPaise(2_000_000)));
    assert_eq!(kpis.medical_spending, MoneyPaise(500_000));
    assert_eq!(kpis.interest_income_and_tds.amount_paise, Some(MoneyPaise(1_200_000)));
    assert_eq!(kpis.interest_income_and_tds.secondary_paise, Some(MoneyPaise(120_000)));
    assert_eq!(kpis.owed_loans_and_cards.amount_paise, Some(MoneyPaise(2_000_000)));
    assert_eq!(kpis.due_next_30_days.count, Some(2));
    assert_eq!(kpis.data_up_to_date.count, Some(3)); // 3 of 4 non-estimate accounts fresh
    assert_eq!(kpis.items_to_look_at.count, Some(1));

    let story = build_monthly_money_story("April 2025", &kpis, Some(MoneyPaise(2_500_000)), MoneyPaise(150_000));
    assert!(story.sentences.iter().any(|s| s.text.contains("₹60,000") && s.text.contains("₹20,000")));
    assert!(story.sentences.iter().any(|s| s.text.contains("₹40,000"))); // savings
    assert!(story.sentences.iter().any(|s| s.text.contains("₹5,000")));  // medical
    assert!(story.sentences.iter().any(|s| s.text.contains("lower than the previous month")));
}

#[test]
fn calendar_windows_and_reminder_undo_lifecycle() {
    let today = d(2025, 5, 1);
    let mut items = vec![
        ReminderItem {
            id: "r1".into(), reminder_type: ReminderType::CreditCardDue, title: "Card Bill".into(),
            due_date: d(2025, 5, 10), amount_paise: Some(MoneyPaise(2_000_000)), recurrence: Some("monthly".into()),
            source_label: "icici_cc.pdf".into(), status: ReminderStatus::Open, previous_status: None,
        },
        ReminderItem {
            id: "r2".into(), reminder_type: ReminderType::FdMaturity, title: "FD Maturity".into(),
            due_date: d(2025, 6, 15), amount_paise: Some(MoneyPaise(10_000_000)), recurrence: None,
            source_label: "hdfc_fd.pdf".into(), status: ReminderStatus::Open, previous_status: None,
        },
        ReminderItem {
            id: "r3".into(), reminder_type: ReminderType::InsurancePremium, title: "Health Insurance".into(),
            due_date: d(2025, 7, 20), amount_paise: Some(MoneyPaise(1_500_000)), recurrence: Some("yearly".into()),
            source_label: "entered by you".into(), status: ReminderStatus::Open, previous_status: None,
        },
    ];

    assert_eq!(upcoming_reminders(&items, today, 30).len(), 1);
    assert_eq!(upcoming_reminders(&items, today, 60).len(), 2);
    assert_eq!(upcoming_reminders(&items, today, 90).len(), 3);

    items[0].mark_done();
    assert_eq!(items[0].status, ReminderStatus::Done);
    assert!(items[0].undo());
    assert_eq!(items[0].status, ReminderStatus::Open);

    let mut h = HealthItem {
        id: "h1".into(), priority: 1, title: "FD interest difference".into(),
        explanation: "Item to verify: recorded interest differs from expected by ₹200.".into(),
        amount_paise: Some(MoneyPaise(20_000)), source_label: "hdfc_fd.pdf".into(),
        related_ids: vec!["a2".into()], next_action: HealthAction::Review, status: HealthStatus::Open,
    };
    h.apply_action(HealthAction::Confirm);
    assert_eq!(h.status, HealthStatus::Confirmed);
}
