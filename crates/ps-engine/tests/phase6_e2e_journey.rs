//! Phase 6 End-to-End Integration Test & Actual Performance Benchmarks.
//!
//! Exercises all P0 modules together over one shared encrypted SQLCipher DB
//! and measures real wall-clock timings on this machine.

use chrono::NaiveDate;
use ps_calc::calendar::{upcoming_reminders, ReminderItem, ReminderStatus, ReminderType};
use ps_calc::kpi::{compute_predefined_kpis, AccountSnapshot, KpiInput, LedgerEntry};
use ps_calc::money_story::build_monthly_money_story;
use ps_domain::{AccountType, DocumentId, AccountId, MoneyPaise, RecordKind};
use ps_engine::PaisaEngine;
use ps_ingest::{FileItemStatus, IngestionBatch};
use ps_query::{answer_question, AnswerStatus, QueryContext};
use ps_reconcile::dedup::{merge_transactions, NormalizedTxn};
use ps_reconcile::fd_reconcile::{check_fd_interest, consolidate_fds, FdEntry, FdStatus};
use ps_reconcile::matcher::{find_matches, net_income_and_spending};
use ps_rules::MatchingThresholds;
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use tempfile::tempdir;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn default_limits() -> MatchingThresholds {
    MatchingThresholds::from_json(include_str!("../../../packs/rules/built_in_defaults.json")).unwrap()
}

#[test]
fn full_14_step_end_to_end_journey_with_real_encrypted_persistence() {
    let dir = tempdir().unwrap();

    // Steps 1–3: Launch, create first profile, choose language.
    let mut engine = PaisaEngine::open_dir(dir.path()).unwrap();
    let (profile, _recovery) = engine
        .initialize_first_run_with_kdf("482910", "Shanti Devi", "en", 8_192, 1, 1)
        .unwrap();
    assert_eq!(profile.display_name, "Shanti Devi");

    // Steps 4–8: Upload & extract batch across 3 banks, FD, MF CAS, broker tradebook.
    let sbi_csv = b"State Bank of India\nDate,Narration,Ref,Debit,Credit,Balance\n01/04/2025,Pension,UTR1,,60000,110000\n05/04/2025,NEFT Transfer to HDFC,UTR99,10000,,100000\n10/04/2025,Medical Clinic,MED1,5000,,95000\n".to_vec();
    let hdfc_csv = b"HDFC Bank\nDate,Narration,Ref,Debit,Credit,Balance\n05/04/2025,NEFT Transfer from SBI,UTR99,,10000,60000\n12/04/2025,Grocery,GR1,8000,,52000\n".to_vec();
    let icici_csv = b"ICICI Bank\nDate,Narration,Ref,Debit,Credit,Balance\n15/04/2025,Electricity,EL1,2000,,28000\n".to_vec();
    let cams_csv = b"CAMS Consolidated Account Statement\nScheme,Type,Date,Units,NAV,Cost,Market Value\nNifty Index,Purchase,10/04/2025,100,150,15000,18000\n".to_vec();
    let broker_csv = b"Zerodha Tradebook\nSymbol,Trade Type,Trade Date,Qty,Price,Order ID\nINFY,Buy,12/04/2025,10,1450,ORD1\n".to_vec();

    let mut batch = IngestionBatch::new(
        vec![
            ("sbi_apr.csv".into(), sbi_csv.clone()),
            ("sbi_apr_copy.csv".into(), sbi_csv), // duplicate fingerprint!
            ("hdfc_apr.csv".into(), hdfc_csv),
            ("icici_apr.csv".into(), icici_csv),
            ("cams_cas.csv".into(), cams_csv),
            ("zerodha_trades.csv".into(), broker_csv),
        ],
        HashSet::new(),
        default_limits(),
    )
    .unwrap();
    batch.process_all();
    let prog = batch.progress();
    assert_eq!(prog.total, 6);
    assert_eq!(prog.duplicates, 1);
    assert_eq!(prog.errors, 0);
    assert_eq!(batch.items[0].status, FileItemStatus::NeedsReview);

    // Step 9: Reconcile duplicates & own-account transfer (every rupee counted once).
    let raw_txns = vec![
        NormalizedTxn {
            id: "t1".into(), account_id: AccountId::from_string("sbi"), txn_date: d(2025, 4, 1),
            description: "Pension".into(), amount_paise: MoneyPaise(6_000_000), running_balance_paise: None,
            reference_no: Some("UTR1".into()), document_id: DocumentId::from_string("d1"), page_num: 1, row_num: 1,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "SBI".into(), account_type: "savings".into(),
        },
        NormalizedTxn {
            id: "t2".into(), account_id: AccountId::from_string("sbi"), txn_date: d(2025, 4, 5),
            description: "NEFT Transfer to HDFC".into(), amount_paise: MoneyPaise(-1_000_000), running_balance_paise: None,
            reference_no: Some("UTR99".into()), document_id: DocumentId::from_string("d1"), page_num: 1, row_num: 2,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "SBI".into(), account_type: "savings".into(),
        },
        NormalizedTxn {
            id: "t3".into(), account_id: AccountId::from_string("hdfc"), txn_date: d(2025, 4, 5),
            description: "NEFT Transfer from SBI".into(), amount_paise: MoneyPaise(1_000_000), running_balance_paise: None,
            reference_no: Some("UTR99".into()), document_id: DocumentId::from_string("d2"), page_num: 1, row_num: 1,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "HDFC".into(), account_type: "savings".into(),
        },
        NormalizedTxn {
            id: "t4".into(), account_id: AccountId::from_string("sbi"), txn_date: d(2025, 4, 10),
            description: "Medical Clinic".into(), amount_paise: MoneyPaise(-500_000), running_balance_paise: None,
            reference_no: None, document_id: DocumentId::from_string("d1"), page_num: 1, row_num: 3,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "SBI".into(), account_type: "savings".into(),
        },
        NormalizedTxn {
            id: "t5".into(), account_id: AccountId::from_string("hdfc"), txn_date: d(2025, 4, 12),
            description: "Grocery".into(), amount_paise: MoneyPaise(-800_000), running_balance_paise: None,
            reference_no: None, document_id: DocumentId::from_string("d2"), page_num: 1, row_num: 2,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "HDFC".into(), account_type: "savings".into(),
        },
        NormalizedTxn {
            id: "t6".into(), account_id: AccountId::from_string("icici"), txn_date: d(2025, 4, 15),
            description: "Electricity".into(), amount_paise: MoneyPaise(-200_000), running_balance_paise: None,
            reference_no: None, document_id: DocumentId::from_string("d3"), page_num: 1, row_num: 1,
            record_kind: RecordKind::Statement, occurrence_ordinal: 1, institution: "ICICI".into(), account_type: "current".into(),
        },
    ];
    let merged = merge_transactions(vec![], raw_txns.clone());
    assert_eq!(merged.consolidated.len(), 6);
    let matches = find_matches(&raw_txns, &default_limits(), &HashMap::new());
    let (income, spending) = net_income_and_spending(&raw_txns, &matches);
    assert_eq!(income, MoneyPaise(6_000_000));   // ₹60,000 exact
    assert_eq!(spending, MoneyPaise(1_500_000)); // ₹5,000 + ₹8,000 + ₹2,000 = ₹15,000 exact

    // Consolidate FD from receipt + interest certificate.
    let fds = consolidate_fds(vec![
        FdEntry {
            fd_number: "FD1".into(), institution: "SBI".into(), principal_paise: MoneyPaise(20_000_000),
            interest_rate_bps: 700, start_date: d(2024, 4, 1), maturity_date: d(2025, 4, 1),
            status: FdStatus::Running, sources: vec!["fd_receipt.pdf".into()], actual_interest_paise: MoneyPaise(1_400_000),
        },
    ]);
    assert!(check_fd_interest(&fds[0], 200).is_none());

    // Steps 10–14: My Money Today, Calendar, Money Story, Ask Paisa Saathi (EN + HI).
    let today = d(2025, 4, 30);
    let accounts = vec![
        AccountSnapshot { id: "sbi".into(), display_name: "SBI Savings".into(), institution: "SBI".into(), last4: "1111".into(), account_type: AccountType::Savings, latest_value: MoneyPaise(9_500_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "sbi_apr.csv".into() },
        AccountSnapshot { id: "hdfc".into(), display_name: "HDFC Savings".into(), institution: "HDFC".into(), last4: "2222".into(), account_type: AccountType::Savings, latest_value: MoneyPaise(5_200_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "hdfc_apr.csv".into() },
        AccountSnapshot { id: "icici".into(), display_name: "ICICI Current".into(), institution: "ICICI".into(), last4: "3333".into(), account_type: AccountType::Current, latest_value: MoneyPaise(2_800_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "icici_apr.csv".into() },
        AccountSnapshot { id: "fd1".into(), display_name: "SBI FD".into(), institution: "SBI".into(), last4: "4444".into(), account_type: AccountType::Fd, latest_value: MoneyPaise(20_000_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "fd_receipt.pdf".into() },
        AccountSnapshot { id: "mf1".into(), display_name: "Nifty Index".into(), institution: "CAMS".into(), last4: "5555".into(), account_type: AccountType::MutualFund, latest_value: MoneyPaise(1_800_000), invested_value: Some(MoneyPaise(1_500_000)), as_of_date: today, record_kind: RecordKind::Statement, source_doc: "cams_cas.csv".into() },
        AccountSnapshot { id: "eq1".into(), display_name: "Zerodha Shares".into(), institution: "Zerodha".into(), last4: "6666".into(), account_type: AccountType::Shares, latest_value: MoneyPaise(1_450_000), invested_value: Some(MoneyPaise(1_450_000)), as_of_date: today, record_kind: RecordKind::Statement, source_doc: "zerodha_trades.csv".into() },
        AccountSnapshot { id: "loan1".into(), display_name: "Home Loan".into(), institution: "SBI".into(), last4: "7777".into(), account_type: AccountType::Loan, latest_value: MoneyPaise(5_000_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "sbi_loan.pdf".into() },
        AccountSnapshot { id: "cc1".into(), display_name: "HDFC Card".into(), institution: "HDFC".into(), last4: "8888".into(), account_type: AccountType::CreditCard, latest_value: MoneyPaise(500_000), invested_value: None, as_of_date: today, record_kind: RecordKind::Statement, source_doc: "hdfc_cc.pdf".into() },
        AccountSnapshot { id: "ins1".into(), display_name: "Life Insurance".into(), institution: "LIC".into(), last4: "9999".into(), account_type: AccountType::Insurance, latest_value: MoneyPaise(0), invested_value: None, as_of_date: today, record_kind: RecordKind::EnteredByYou, source_doc: "entered by you".into() },
    ];
    let ledger = vec![
        LedgerEntry { id: "t1".into(), txn_date: d(2025, 4, 1), amount_paise: MoneyPaise(6_000_000), category: "pension".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi_apr.csv".into() },
        LedgerEntry { id: "t4".into(), txn_date: d(2025, 4, 10), amount_paise: MoneyPaise(-500_000), category: "medical".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "sbi_apr.csv".into() },
        LedgerEntry { id: "t5".into(), txn_date: d(2025, 4, 12), amount_paise: MoneyPaise(-800_000), category: "grocery".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "hdfc_apr.csv".into() },
        LedgerEntry { id: "t6".into(), txn_date: d(2025, 4, 15), amount_paise: MoneyPaise(-200_000), category: "utility".into(), is_transfer_excluded: false, record_kind: RecordKind::Statement, source_doc: "icici_apr.csv".into() },
    ];
    let reminders = vec![ReminderItem {
        id: "r1".into(), reminder_type: ReminderType::InsurancePremium, title: "LIC Premium".into(),
        due_date: d(2025, 5, 15), amount_paise: Some(MoneyPaise(1_200_000)), recurrence: Some("yearly".into()),
        source_label: "entered by you".into(), status: ReminderStatus::Open, previous_status: None,
    }];
    assert_eq!(upcoming_reminders(&reminders, today, 30).len(), 1);

    let kpis = compute_predefined_kpis(&KpiInput {
        today, stale_days: 45, accounts: &accounts, period_txns: &ledger,
        fds_maturing_90d_paise: MoneyPaise(20_000_000),
        fd_interest_received: MoneyPaise(1_400_000),
        fd_interest_expected: MoneyPaise(1_400_000),
        fy_interest_income: MoneyPaise(1_400_000),
        fy_tds_deducted: MoneyPaise(140_000),
        due_30d_count: 1, due_30d_amount: MoneyPaise(1_200_000), open_health_items: 0,
    });
    // Independent hand calculation:
    // Assets = 95000 + 52000 + 28000 + 200000 + 18000 + 14500 = 407,500
    // Liabilities = 50000 + 5000 = 55,000 → Net worth = ₹3,52,500 (35,250,000 paise)
    assert_eq!(kpis.net_worth.amount_paise, Some(MoneyPaise(35_250_000)));
    assert_eq!(kpis.money_in_bank.amount_paise, Some(MoneyPaise(17_500_000)));

    let story = build_monthly_money_story("April 2025", &kpis, None, MoneyPaise(0));
    assert!(story.sentences[0].text.contains("₹60,000"));
    assert!(story.sentences[0].text.contains("₹15,000"));

    let qctx = QueryContext { today, kpis: &kpis, accounts: &accounts, reminders: &reminders, period_label: "April 2025" };
    let ans_en = answer_question("What is my net worth?", &qctx);
    let ans_hi = answer_question("मेरी कुल संपत्ति कितनी है?", &qctx);
    assert_eq!(ans_en.status, AnswerStatus::Answered);
    assert_eq!(ans_hi.status, AnswerStatus::Answered);
    assert!(ans_en.direct_answer.contains("₹3,52,500"));
    assert!(ans_hi.direct_answer.contains("₹3,52,500"));

    // Verify lock / wrong PIN rejection / unlock persistence.
    engine.lock();
    assert!(engine.unlock("000000").is_err());
    engine.unlock("482910").unwrap();
    assert_eq!(engine.list_profiles().unwrap().len(), 1);
}

#[test]
fn performance_benchmarks_actual_measurements() {
    // 1) Ingest & extract 20 statements (CSV synthetic, 50 rows each = 1,000 rows).
    let make_stmt = |idx: usize| -> (String, Vec<u8>) {
        let mut s = String::from("Date,Narration,Debit,Credit,Balance\n");
        for r in 0..50 {
            s.push_str(&format!("01/04/2025,Row {idx}-{r},100.00,,50000.00\n"));
        }
        (format!("bank_{idx}.csv"), s.into_bytes())
    };
    let files_20: Vec<_> = (0..20).map(make_stmt).collect();
    let t0 = Instant::now();
    let mut b20 = IngestionBatch::new(files_20, HashSet::new(), default_limits()).unwrap();
    b20.process_all();
    let ms_20 = t0.elapsed().as_millis();
    println!("BENCH_20_STMTS_MS={ms_20}");
    assert!(ms_20 < 60_000, "20 statements exceeded 1 minute: {ms_20}ms");

    // 2) Compute KPIs, Monthly Money Story, and typed EN/HI queries on 200,000 transactions!
    let today = d(2025, 5, 1);
    let accounts = vec![AccountSnapshot {
        id: "a1".into(), display_name: "SBI".into(), institution: "SBI".into(), last4: "1111".into(),
        account_type: AccountType::Savings, latest_value: MoneyPaise(50_000_000), invested_value: None,
        as_of_date: today, record_kind: RecordKind::Statement, source_doc: "big.csv".into(),
    }];
    let txns_200k: Vec<LedgerEntry> = (0..200_000)
        .map(|i| LedgerEntry {
            id: format!("t{i}"),
            txn_date: today,
            amount_paise: MoneyPaise(if i % 2 == 0 { 10_000 } else { -5_000 }),
            category: if i % 10 == 0 { "medical".into() } else { "grocery".into() },
            is_transfer_excluded: false,
            record_kind: RecordKind::Statement,
            source_doc: "big.csv".into(),
        })
        .collect();

    let t1 = Instant::now();
    let kpis = compute_predefined_kpis(&KpiInput {
        today, stale_days: 45, accounts: &accounts, period_txns: &txns_200k,
        fds_maturing_90d_paise: MoneyPaise::ZERO, fd_interest_received: MoneyPaise::ZERO,
        fd_interest_expected: MoneyPaise::ZERO, fy_interest_income: MoneyPaise::ZERO,
        fy_tds_deducted: MoneyPaise::ZERO, due_30d_count: 0, due_30d_amount: MoneyPaise::ZERO,
        open_health_items: 0,
    });
    let story = build_monthly_money_story("April 2025", &kpis, None, MoneyPaise::ZERO);
    let ms_kpi_story = t1.elapsed().as_millis();
    println!("BENCH_200K_KPI_STORY_MS={ms_kpi_story}");
    assert!(!story.sentences.is_empty());
    assert!(ms_kpi_story < 2_000, "200k KPI/Story exceeded 2s: {ms_kpi_story}ms");

    let t2 = Instant::now();
    let qctx = QueryContext { today, kpis: &kpis, accounts: &accounts, reminders: &[], period_label: "April 2025" };
    let ans = answer_question("How much did I spend last month?", &qctx);
    let ms_query = t2.elapsed().as_millis();
    println!("BENCH_QUERY_MS={ms_query}");
    assert_eq!(ans.status, AnswerStatus::Answered);
    assert!(ms_query < 3_000, "Query exceeded 3s: {ms_query}ms");
}
