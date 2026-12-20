//! Phase 14 — Golden Dataset & Metamorphic Financial Property Tests.

use chrono::NaiveDate;
use ps_domain::{AccountId, DocumentId, MoneyPaise, RecordKind};
use ps_reconcile::dedup::{merge_transactions, NormalizedTxn};
use ps_reconcile::fd_reconcile::{
    expected_fd_interest, net_interest_after_tds, premature_closure_interest, CompoundingMode,
    FdEntry, FdStatus,
};
use ps_reconcile::matcher::{find_matches, net_income_and_spending};
use ps_rules::engine::{CategoryRule, RuleEngine, RuleTargetTxn};
use ps_rules::MatchingThresholds;
use std::collections::HashMap;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn default_thresholds() -> MatchingThresholds {
    MatchingThresholds::from_json(include_str!("../../../packs/rules/built_in_defaults.json")).unwrap()
}

fn mk_txn(id: &str, acct: &str, date: NaiveDate, desc: &str, paise: i64, doc: &str, row: usize) -> NormalizedTxn {
    NormalizedTxn {
        id: id.into(),
        account_id: AccountId::from_string(acct),
        txn_date: date,
        description: desc.into(),
        amount_paise: MoneyPaise(paise),
        running_balance_paise: None,
        reference_no: None,
        document_id: DocumentId::from_string(doc),
        page_num: 1,
        row_num: row,
        record_kind: RecordKind::Statement,
        occurrence_ordinal: 1,
        institution: "SBI".into(),
        account_type: "savings".into(),
    }
}

#[test]
fn fd_conventions_premature_closure_and_tds() {
    let fd = FdEntry {
        fd_number: "FD-GOLD-1".into(),
        institution: "SBI".into(),
        principal_paise: MoneyPaise(10_000_000), // ₹1,00,000
        interest_rate_bps: 800,                  // 8.00%
        start_date: d(2024, 4, 1),
        maturity_date: d(2025, 4, 1),
        status: FdStatus::Running,
        sources: vec!["fd.pdf".into()],
        actual_interest_paise: MoneyPaise::ZERO,
    };

    let simple = expected_fd_interest(&fd, CompoundingMode::Simple);
    let q_comp = expected_fd_interest(&fd, CompoundingMode::Quarterly);
    let q_pay = expected_fd_interest(&fd, CompoundingMode::QuarterlyPayout);
    let m_pay = expected_fd_interest(&fd, CompoundingMode::MonthlyPayout);
    assert_eq!(simple, MoneyPaise(800_000));
    assert_eq!(q_comp, MoneyPaise(824_322));
    assert_eq!(q_pay, MoneyPaise(800_000));
    assert_eq!(m_pay, MoneyPaise(800_000));

    // Premature closure after 182 days with 1% (100 bps) penalty → effective 7.00% simple
    let prem = premature_closure_interest(&fd, d(2024, 9, 30), 100, CompoundingMode::Simple);
    // Hand calc: 100,000 * 0.07 * 182 / 365 = ₹3,490.41 (349_041 paise)
    assert_eq!(prem, MoneyPaise(349_041));

    // Net interest after 10% TDS on ₹8,243.22 (TDS = ₹824.32)
    assert_eq!(
        net_interest_after_tds(q_comp, MoneyPaise(82_432)),
        MoneyPaise(741_890)
    );
}

#[test]
fn metamorphic_financial_properties() {
    let base = vec![
        mk_txn("t1", "sbi", d(2025, 4, 1), "Pension", 6_000_000, "d1", 1),
        mk_txn("t2", "sbi", d(2025, 4, 5), "ATM Cash", -50_000, "d1", 2),
    ];

    // Property 1: Re-uploading the exact same statement does NOT change totals or row count.
    let m1 = merge_transactions(vec![], base.clone());
    let m2 = merge_transactions(m1.consolidated.clone(), base.clone());
    assert_eq!(m1.consolidated.len(), m2.consolidated.len());
    let sum1: i64 = m1.consolidated.iter().map(|c| c.canonical.amount_paise.as_paise()).sum();
    let sum2: i64 = m2.consolidated.iter().map(|c| c.canonical.amount_paise.as_paise()).sum();
    assert_eq!(sum1, sum2);

    // Property 2: Adding a matching opposite leg of a transfer (with shared UTR) creates 0 net income/spending change.
    let mut tr_out = mk_txn("tr_out", "sbi", d(2025, 4, 6), "NEFT Transfer", -1_000_000, "d1", 2);
    tr_out.reference_no = Some("UTR777".into());
    let mut tr_in = mk_txn("tr_in", "hdfc", d(2025, 4, 6), "NEFT Transfer", 1_000_000, "d2", 1);
    tr_in.reference_no = Some("UTR777".into());
    let with_transfer = vec![
        mk_txn("t1", "sbi", d(2025, 4, 1), "Pension", 6_000_000, "d1", 1),
        tr_out,
        tr_in,
    ];
    let matches = find_matches(&with_transfer, &default_thresholds(), &HashMap::new());
    let (inc, spd) = net_income_and_spending(&with_transfer, &matches);
    assert_eq!(inc, MoneyPaise(6_000_000));
    assert_eq!(spd, MoneyPaise(0));

    // Property 3: Adding a genuine second identical ₹500 ATM withdrawal DOES decrease total by ₹500.
    let with_twin = vec![
        mk_txn("t1", "sbi", d(2025, 4, 1), "Pension", 6_000_000, "d1", 1),
        mk_txn("t2", "sbi", d(2025, 4, 5), "ATM Cash", -50_000, "d1", 2),
        mk_txn("t3", "sbi", d(2025, 4, 5), "ATM Cash", -50_000, "d1", 3),
    ];
    let m3 = merge_transactions(vec![], with_twin);
    let sum3: i64 = m3.consolidated.iter().map(|c| c.canonical.amount_paise.as_paise()).sum();
    assert_eq!(sum3, sum1 - 50_000);

    // Property 4: Formatting INR never alters stored integer paise.
    let val = MoneyPaise(12_000_000);
    let _formatted = val.format_inr();
    assert_eq!(val.as_paise(), 12_000_000);

    // Property 5: Reversal exactly cancels original debit.
    assert_eq!(MoneyPaise(-123_456) + MoneyPaise(123_456), MoneyPaise::ZERO);

    // Property 6: Rule change updates classification deterministically and undo restores prior state.
    let mut rules = RuleEngine::with_builtins();
    let rt = RuleTargetTxn {
        id: "x1".into(),
        account_id: "sbi".into(),
        description: "City Clinic".into(),
        amount_paise: MoneyPaise(-100_000),
        current_category: "other".into(),
    };
    assert_eq!(rules.classify(&rt), "medical");
    rules.add_or_update(CategoryRule {
        id: "override".into(),
        priority: 1,
        enabled: true,
        keyword: "clinic".into(),
        account_filter: None,
        min_abs_paise: None,
        max_abs_paise: None,
        target_category: "health_special".into(),
        is_builtin: false,
    });
    assert_eq!(rules.classify(&rt), "health_special");
    assert!(rules.undo());
    assert_eq!(rules.classify(&rt), "medical");
}
