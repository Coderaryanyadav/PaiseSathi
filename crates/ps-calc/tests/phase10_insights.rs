//! Phase 10 acceptance tests: FR-9, FR-72, FR-73, FR-74, FR-75.

use chrono::NaiveDate;
use ps_calc::calendar::{ReminderItem, ReminderStatus, ReminderType};
use ps_calc::insights::{
    detect_unusual_activity, filter_emergency_summary, find_missing_expected_income,
    project_retirement_cashflow, EmergencySummaryData, EmergencySummarySelection,
    QuickCashEntry, RetirementAssumptions, UnusualKind, UnusualThresholds,
};
use ps_calc::kpi::LedgerEntry;
use ps_domain::{MoneyPaise, RecordKind};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn quick_cash_entry_always_tagged_entered_by_you() {
    let entry = QuickCashEntry::new(
        "c1",
        d(2025, 5, 2),
        false,
        MoneyPaise(50_000),
        "grocery",
        Some("Vegetables".into()),
        false,
    );
    assert_eq!(entry.record_kind, RecordKind::EnteredByYou);
    let ledger = entry.to_ledger_entry();
    assert_eq!(ledger.record_kind, RecordKind::EnteredByYou);
    assert_eq!(ledger.amount_paise, MoneyPaise(-50_000));
    assert_eq!(ledger.source_doc, "entered by you");
}

#[test]
fn unusual_activity_and_missing_income_always_items_to_verify() {
    let txns = vec![
        LedgerEntry { id: "u1".into(), txn_date: d(2025, 5, 1), amount_paise: MoneyPaise(-5_000_000), category: "cash".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi.csv".into() },
        LedgerEntry { id: "u2".into(), txn_date: d(2025, 5, 2), amount_paise: MoneyPaise(-200_000), category: "utility".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi.csv".into() },
        LedgerEntry { id: "u3".into(), txn_date: d(2025, 5, 3), amount_paise: MoneyPaise(-200_000), category: "utility".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi.csv".into() },
    ];
    let flags = detect_unusual_activity(
        &txns,
        Some(MoneyPaise(2_000_000)),
        &UnusualThresholds {
            large_withdrawal_paise: MoneyPaise(2_500_000),
            spending_spike_pct: 50,
            duplicate_window_days: 3,
        },
    );
    assert!(flags.iter().any(|f| f.kind == UnusualKind::LargeWithdrawal));
    assert!(flags.iter().any(|f| f.kind == UnusualKind::DuplicateLookingPayment));
    assert!(flags.iter().any(|f| f.kind == UnusualKind::SpendingSpike));
    assert!(flags.iter().all(|f| f.label == "item to verify"));

    let reminders = vec![ReminderItem {
        id: "p1".into(),
        reminder_type: ReminderType::ExpectedPension,
        title: "Monthly Pension".into(),
        due_date: d(2025, 5, 1),
        amount_paise: Some(MoneyPaise(4_000_000)),
        recurrence: Some("monthly".into()),
        source_label: "entered by you".into(),
        status: ReminderStatus::Open,
        previous_status: None,
    }];
    let missing = find_missing_expected_income(&reminders, &txns, 5);
    assert_eq!(missing.len(), 1);
    assert!(missing[0].message.contains("not proof that it was missed"));
}

#[test]
fn retirement_planner_labelled_estimate_and_emergency_summary_respects_selection() {
    let plan = project_retirement_cashflow(RetirementAssumptions {
        monthly_income_paise: MoneyPaise(6_000_000),  // ₹60,000
        monthly_expense_paise: MoneyPaise(4_000_000), // ₹40,000
        years: 3,
        annual_inflation_bps: 600,     // 6%
        annual_income_growth_bps: 0,   // flat pension
    });
    assert_eq!(plan.record_kind, RecordKind::Estimate);
    assert_eq!(plan.projections.len(), 3);
    assert_eq!(plan.projections[0].monthly_surplus_paise, MoneyPaise(2_000_000));
    assert_eq!(plan.projections[1].monthly_expense_paise, MoneyPaise(4_240_000)); // ₹42,400 exact

    let full = EmergencySummaryData {
        institutions: vec!["SBI".into()],
        masked_accounts: vec!["••1234".into()],
        fd_references: vec!["FD99".into()],
        obligations: vec!["Home Loan".into()],
        nominees: vec!["Mohan".into()],
        emergency_contacts: vec!["+91-90000-00000".into()],
    };
    let filtered = filter_emergency_summary(
        &full,
        &EmergencySummarySelection {
            include_institutions: true,
            include_masked_accounts: false,
            include_fd_refs: true,
            include_obligations: false,
            include_nominees: true,
            include_emergency_contacts: false,
        },
    );
    assert_eq!(filtered.institutions, vec!["SBI"]);
    assert!(filtered.masked_accounts.is_empty());
    assert!(filtered.obligations.is_empty());
    assert!(filtered.emergency_contacts.is_empty());
    assert_eq!(filtered.nominees, vec!["Mohan"]);
}
