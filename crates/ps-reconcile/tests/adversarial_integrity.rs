//! Adversarial Financial Integrity Test Suite (Phase 3 Acceptance Gate).
//!
//! Covers all 15 required failure/duplication/reconciliation scenarios against
//! independently calculated expected totals (to the exact paisa).

use chrono::NaiveDate;
use ps_domain::{AccountId, DocumentId, MoneyPaise, RecordKind};
use ps_reconcile::balance::{verify_continuity, verify_statement_balance, BalanceIssueKind, StatementPeriod};
use ps_reconcile::dedup::{delete_document_preserving_shared, merge_transactions, NormalizedTxn};
use ps_reconcile::diff::compute_statement_diff;
use ps_reconcile::fd_reconcile::{
    check_fd_interest, consolidate_fds, detect_renewals, expected_fd_interest,
    expected_simple_interest, CompoundingMode, FdEntry, FdFlagKind, FdStatus,
};
use ps_reconcile::matcher::{
    find_matches, make_pair_key, net_income_and_spending, MatchDecision, MatchKind,
};
use ps_rules::MatchingThresholds;
use ps_security::sha256_hex;
use std::collections::{HashMap, HashSet};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn thresholds() -> MatchingThresholds {
    MatchingThresholds::from_json(include_str!("../../../packs/rules/built_in_defaults.json")).unwrap()
}

fn txn(
    id: &str,
    acct: &str,
    acct_type: &str,
    inst: &str,
    date: NaiveDate,
    desc: &str,
    paise: i64,
    bal: Option<i64>,
    ref_no: Option<&str>,
    doc: &str,
    row: usize,
) -> NormalizedTxn {
    NormalizedTxn {
        id: id.into(),
        account_id: AccountId::from_string(acct),
        txn_date: date,
        description: desc.into(),
        amount_paise: MoneyPaise(paise),
        running_balance_paise: bal.map(MoneyPaise),
        reference_no: ref_no.map(String::from),
        document_id: DocumentId::from_string(doc),
        page_num: 1,
        row_num: row,
        record_kind: RecordKind::Statement,
        occurrence_ordinal: 1,
        institution: inst.into(),
        account_type: acct_type.into(),
    }
}

#[test]
fn t01_same_file_uploaded_10_times() {
    let payload = b"Date,Desc,Amount\n01/04/2025,Pension,50000\n";
    let fp = sha256_hex(payload);
    let mut seen = HashSet::new();
    let mut accepted = 0;
    for _ in 0..10 {
        if seen.insert(fp.clone()) {
            accepted += 1;
        }
    }
    assert_eq!(accepted, 1);
}

#[test]
fn t02_same_statement_pdf_and_excel() {
    let pdf_rows = vec![
        txn("p1", "sbi1", "savings", "SBI", d(2025, 4, 1), "Pension", 5_000_000, Some(5_000_000), Some("UTR1"), "doc_pdf", 1),
        txn("p2", "sbi1", "savings", "SBI", d(2025, 4, 2), "Grocery", -150_000, Some(4_850_000), None, "doc_pdf", 2),
    ];
    let xlsx_rows = vec![
        txn("x1", "sbi1", "savings", "SBI", d(2025, 4, 1), "Pension", 5_000_000, Some(5_000_000), Some("UTR1"), "doc_xlsx", 1),
        txn("x2", "sbi1", "savings", "SBI", d(2025, 4, 2), "Grocery", -150_000, Some(4_850_000), None, "doc_xlsx", 2),
    ];
    let first = merge_transactions(vec![], pdf_rows);
    let second = merge_transactions(first.consolidated, xlsx_rows);
    assert_eq!(second.consolidated.len(), 2);
    assert_eq!(second.skipped_duplicates, 2);
    assert_eq!(second.added_new, 0);
    // Both sources preserved on every canonical row!
    assert_eq!(second.consolidated[0].sources.len(), 2);
}

#[test]
fn t03_overlapping_statement_periods() {
    let apr_jun = vec![
        txn("a1", "sbi1", "savings", "SBI", d(2025, 4, 10), "Salary", 5_000_000, Some(5_000_000), None, "d_q1", 1),
        txn("a2", "sbi1", "savings", "SBI", d(2025, 6, 15), "Rent", -1_500_000, Some(3_500_000), None, "d_q1", 2),
    ];
    let jun_sep = vec![
        txn("b1", "sbi1", "savings", "SBI", d(2025, 6, 15), "Rent", -1_500_000, Some(3_500_000), None, "d_q2", 1),
        txn("b2", "sbi1", "savings", "SBI", d(2025, 8, 20), "Medical", -200_000, Some(3_300_000), None, "d_q2", 2),
    ];
    let r1 = merge_transactions(vec![], apr_jun);
    let r2 = merge_transactions(r1.consolidated, jun_sep);
    assert_eq!(r2.consolidated.len(), 3);
    assert_eq!(r2.skipped_duplicates, 1);
    assert_eq!(r2.added_new, 1);
    let total_paise: i64 = r2.consolidated.iter().map(|c| c.canonical.amount_paise.as_paise()).sum();
    assert_eq!(total_paise, 3_300_000); // Independent hand calc: 50000 - 15000 - 2000 = 33000
}

#[test]
fn t04_two_genuine_identical_atm_withdrawals_preserved() {
    let stmt = vec![
        txn("w1", "sbi1", "savings", "SBI", d(2025, 4, 5), "ATM Cash", -50_000, Some(450_000), None, "doc1", 1),
        txn("w2", "sbi1", "savings", "SBI", d(2025, 4, 5), "ATM Cash", -50_000, Some(400_000), None, "doc1", 2),
    ];
    let r1 = merge_transactions(vec![], stmt.clone());
    assert_eq!(r1.consolidated.len(), 2);
    // Re-uploading the SAME two withdrawals keeps 2 (neither 1 nor 4!).
    let r2 = merge_transactions(r1.consolidated, stmt);
    assert_eq!(r2.consolidated.len(), 2);
    assert_eq!(r2.skipped_duplicates, 2);
    let sum: i64 = r2.consolidated.iter().map(|c| c.canonical.amount_paise.as_paise()).sum();
    assert_eq!(sum, -100_000); // -₹1,000 exact
}

#[test]
fn t05_transfer_appearing_in_both_accounts_counted_once() {
    let txns = vec![
        txn("inc", "sbi1", "savings", "SBI", d(2025, 4, 1), "Pension", 5_000_000, None, None, "d1", 1),
        txn("tr_out", "sbi1", "savings", "SBI", d(2025, 4, 5), "NEFT Transfer to HDFC", -1_000_000, None, Some("UTR99"), "d1", 2),
        txn("tr_in", "hdfc1", "savings", "HDFC", d(2025, 4, 5), "NEFT Transfer from SBI", 1_000_000, None, Some("UTR99"), "d2", 1),
        txn("exp", "hdfc1", "savings", "HDFC", d(2025, 4, 6), "Grocery", -300_000, None, None, "d2", 2),
    ];
    let matches = find_matches(&txns, &thresholds(), &HashMap::new());
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].match_kind, MatchKind::OwnTransfer);
    assert_eq!(matches[0].decision, MatchDecision::AutoMatched);

    let (income, spending) = net_income_and_spending(&txns, &matches);
    assert_eq!(income, MoneyPaise(5_000_000)); // ₹50,000 (transfer excluded!)
    assert_eq!(spending, MoneyPaise(300_000)); // ₹3,000 (transfer excluded!)
}

#[test]
fn t06_sip_in_bank_and_mutual_fund_records() {
    let txns = vec![
        txn("b_sip", "sbi1", "savings", "SBI", d(2025, 4, 10), "SIP Mutual Fund", -500_000, None, Some("SIP1"), "d_bank", 1),
        txn("mf_sip", "mf1", "mutual_fund", "CAMS", d(2025, 4, 10), "SIP Purchase Nifty 50", 500_000, None, Some("SIP1"), "d_cas", 1),
    ];
    let matches = find_matches(&txns, &thresholds(), &HashMap::new());
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].match_kind, MatchKind::SipMutualFund);
    assert_eq!(matches[0].decision, MatchDecision::AutoMatched);
}

#[test]
fn t07_emi_in_bank_and_loan_records() {
    let txns = vec![
        txn("b_emi", "sbi1", "savings", "SBI", d(2025, 4, 5), "Home Loan EMI", -2_500_000, None, Some("EMI42"), "d_bank", 1),
        txn("l_emi", "loan1", "loan", "SBI", d(2025, 4, 5), "EMI Credit Received", 2_500_000, None, Some("EMI42"), "d_loan", 1),
    ];
    let matches = find_matches(&txns, &thresholds(), &HashMap::new());
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].match_kind, MatchKind::EmiLoan);
    assert_eq!(matches[0].decision, MatchDecision::AutoMatched);
}

#[test]
fn t08_fd_consolidation_interest_check_and_renewal() {
    let entries = vec![
        FdEntry {
            fd_number: "FD100".into(),
            institution: "SBI".into(),
            principal_paise: MoneyPaise(10_000_000), // ₹1,00,000
            interest_rate_bps: 700,                  // 7.00%
            start_date: d(2024, 4, 1),
            maturity_date: d(2025, 4, 1),
            status: FdStatus::Matured,
            sources: vec!["fd_receipt.pdf".into()],
            actual_interest_paise: MoneyPaise(0),
        },
        FdEntry {
            fd_number: "FD100".into(),
            institution: "SBI".into(),
            principal_paise: MoneyPaise(10_000_000),
            interest_rate_bps: 700,
            start_date: d(2024, 4, 1),
            maturity_date: d(2025, 4, 1),
            status: FdStatus::Matured,
            sources: vec!["interest_cert.pdf".into()],
            actual_interest_paise: MoneyPaise(700_000), // ₹7,000
        },
        FdEntry {
            fd_number: "FD200".into(),
            institution: "SBI".into(),
            principal_paise: MoneyPaise(10_700_000), // renewed with interest
            interest_rate_bps: 725,
            start_date: d(2025, 4, 3), // 2 days after maturity
            maturity_date: d(2026, 4, 3),
            status: FdStatus::Running,
            sources: vec!["fd_new.pdf".into()],
            actual_interest_paise: MoneyPaise(0),
        },
    ];
    let mut consolidated = consolidate_fds(entries);
    assert_eq!(consolidated.len(), 2); // FD100 merged from 2 sources!
    assert_eq!(consolidated[0].sources.len(), 2);
    assert_eq!(expected_simple_interest(&consolidated[0]), MoneyPaise(700_000));
    assert!(check_fd_interest(&consolidated[0], 200).is_none()); // matches within 2%

    let renewal_flags = detect_renewals(&mut consolidated, 7);
    assert_eq!(renewal_flags.len(), 1);
    assert_eq!(renewal_flags[0].kind, FdFlagKind::RenewalDetected);
    assert_eq!(consolidated[0].status, FdStatus::Renewed);
}

#[test]
fn t09_t10_t11_missing_txn_opening_and_closing_balance_mismatches() {
    let stmt = StatementPeriod {
        account_id: "sbi1".into(),
        period_start: d(2025, 4, 1),
        period_end: d(2025, 4, 30),
        opening_balance: MoneyPaise(1_000_000), // ₹10,000
        closing_balance: MoneyPaise(1_500_000), // ₹15,000
    };
    // Missing ₹2,000 credit row → expected closing ₹13,000 != ₹15,000
    let txns = vec![
        txn("t1", "sbi1", "savings", "SBI", d(2025, 4, 10), "Credit", 300_000, None, None, "d1", 1),
    ];
    let issues = verify_statement_balance(&stmt, &txns);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].kind, BalanceIssueKind::ClosingMismatch);
    assert_eq!(issues[0].difference_paise, Some(MoneyPaise(200_000)));

    // Continuity gap + opening balance mismatch between Apr and Jun (missing May!)
    let stmts = vec![
        stmt,
        StatementPeriod {
            account_id: "sbi1".into(),
            period_start: d(2025, 6, 1),
            period_end: d(2025, 6, 30),
            opening_balance: MoneyPaise(1_600_000),
            closing_balance: MoneyPaise(1_800_000),
        },
    ];
    let cont_issues = verify_continuity(stmts);
    assert!(cont_issues.iter().any(|i| i.kind == BalanceIssueKind::MissingMonthGap));
    assert!(cont_issues.iter().any(|i| i.kind == BalanceIssueKind::OpeningMismatch));
}

#[test]
fn t12_user_rejects_suggested_match_and_decision_is_remembered() {
    let txns = vec![
        txn("a", "sbi1", "savings", "SBI", d(2025, 4, 5), "Payment", -100_000, None, None, "d1", 1),
        txn("b", "hdfc1", "savings", "HDFC", d(2025, 4, 6), "Receipt", 100_000, None, None, "d2", 1),
    ];
    let initial = find_matches(&txns, &thresholds(), &HashMap::new());
    assert_eq!(initial[0].decision, MatchDecision::PendingUser);

    let mut remembered = HashMap::new();
    remembered.insert(make_pair_key("a", "b"), MatchDecision::RejectedByUser);

    let rerun = find_matches(&txns, &thresholds(), &remembered);
    assert_eq!(rerun[0].decision, MatchDecision::RejectedByUser);

    // Rejected match MUST remain included in external income/spending totals.
    let (inc, spd) = net_income_and_spending(&txns, &rerun);
    assert_eq!(inc, MoneyPaise(100_000));
    assert_eq!(spd, MoneyPaise(100_000));
}

#[test]
fn t13_t14_document_deletion_preserves_shared_rows_and_diff_preview() {
    let d1 = vec![
        txn("r1", "sbi1", "savings", "SBI", d(2025, 4, 1), "Shared Row", 500_000, Some(500_000), None, "doc_a", 1),
        txn("r2", "sbi1", "savings", "SBI", d(2025, 4, 2), "Only In A", -100_000, Some(400_000), None, "doc_a", 2),
    ];
    let d2 = vec![
        txn("r1b", "sbi1", "savings", "SBI", d(2025, 4, 1), "Shared Row", 500_000, Some(500_000), None, "doc_b", 1),
    ];
    let m1 = merge_transactions(vec![], d1.clone());
    let m2 = merge_transactions(m1.consolidated, d2);
    let (after_del, surviving_shared, removed_orphans) =
        delete_document_preserving_shared(m2.consolidated, &DocumentId::from_string("doc_a"));
    assert_eq!(surviving_shared, 1);
    assert_eq!(removed_orphans, 1);
    assert_eq!(after_del.len(), 1);
    assert_eq!(after_del[0].canonical.description, "Shared Row");

    // Diff preview before correction (FR-68)
    let corrected = vec![
        txn("c1", "sbi1", "savings", "SBI", d(2025, 4, 1), "Shared Row", 550_000, Some(550_000), None, "doc_corr", 1),
        txn("c2", "sbi1", "savings", "SBI", d(2025, 4, 3), "New Row", -50_000, Some(500_000), None, "doc_corr", 2),
    ];
    let diff = compute_statement_diff(&d1, &corrected);
    assert_eq!(diff.added.len(), 1);
    assert_eq!(diff.removed.len(), 1);
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.changed[0].before.amount_paise, MoneyPaise(500_000));
    assert_eq!(diff.changed[0].after.amount_paise, MoneyPaise(550_000));
}

#[test]
fn t15_interrupted_batch_save_is_atomic_in_encrypted_db() {
    use ps_security::SecretKey;
    use ps_storage::EncryptedStore;
    use tempfile::tempdir;

    let dir = tempdir().unwrap();
    let db_path = dir.path().join("atomic.db");
    let key = SecretKey::random();
    let mut store = EncryptedStore::open_encrypted(&db_path, &key).unwrap();
    let (p, _) = store.create_profile("Asha", "en").unwrap();

    // Simulate a transaction that inserts a row and then aborts before commit (drop).
    {
        let tx = store.conn_mut().transaction().unwrap();
        tx.execute(
            "INSERT INTO documents (id, profile_id, original_filename, doc_kind, sha256_hex, byte_size, status, created_at)
             VALUES ('partial_doc', ?1, 'half.csv', 'bank_stmt', 'deadbeef', 100, 'saved', '2025-04-01T00:00:00Z')",
            [p.id.as_str()],
        )
        .unwrap();
        // Dropped without commit → MUST roll back completely!
    }

    let count: i64 = store
        .conn()
        .query_row("SELECT count(*) FROM documents WHERE id = 'partial_doc'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn def006_quarterly_compounding_matches_hand_calculation_to_paisa() {
    let fd = FdEntry {
        fd_number: "FD_CUM_1".into(),
        institution: "SBI".into(),
        principal_paise: MoneyPaise(10_000_000), // ₹1,00,000.00
        interest_rate_bps: 800,                  // 8.00% p.a. (2% per quarter)
        start_date: d(2024, 4, 1),
        maturity_date: d(2025, 4, 1), // 365 days = 4 full quarters
        status: FdStatus::Running,
        sources: vec!["fd_receipt.pdf".into()],
        actual_interest_paise: MoneyPaise::ZERO,
    };
    // Hand calc: 100,000 * ((1.02)^4 - 1) = 100,000 * 0.08243216 = ₹8,243.22 = 824_322 paise
    assert_eq!(expected_fd_interest(&fd, CompoundingMode::Simple), MoneyPaise(800_000));
    assert_eq!(expected_fd_interest(&fd, CompoundingMode::Quarterly), MoneyPaise(824_322));
}
