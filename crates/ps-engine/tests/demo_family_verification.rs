//! Real Fixture Integration Test: feeds ACTUAL generated `test-environment/` PDFs,
//! XLSXs, CSVs, and edge cases through `ps-extract` + `ps-reconcile` + `ps-storage`
//! and asserts exact paisa parity with independent `test-environment/expected-results.json`!

use ps_domain::{AccountType, MaskedLast4, MoneyPaise, RecordKind};
use ps_extract::extract_document;
use ps_extract::model::DocumentKind;
use ps_reconcile::fd_reconcile::{expected_fd_interest, CompoundingMode, FdEntry, FdStatus};
use ps_security::SecretKey;
use ps_storage::EncryptedStore;
use std::path::PathBuf;
use tempfile::tempdir;

fn test_env_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test-environment")
}

#[test]
fn verifies_generated_family_demo_001_fixtures_against_independent_expected_json() {
    let env_dir = test_env_dir();
    let expected_raw = std::fs::read_to_string(env_dir.join("expected-results.json")).unwrap();
    let expected: serde_json::Value = serde_json::from_str(&expected_raw).unwrap();
    let fam = env_dir.join("families/family_demo_001");

    // 1. SBI CSV (split Debit/Credit)
    let sbi_bytes = std::fs::read(fam.join("bank_statements/sbi_savings_4101_fy2025_26.csv")).unwrap();
    let sbi = extract_document("sbi_savings_4101_fy2025_26.csv", &sbi_bytes, None, 500).unwrap();
    assert_eq!(sbi.detected_institution.as_deref(), Some("State Bank of India"));
    assert_eq!(
        sbi.opening_balance_paise.unwrap().as_paise(),
        expected["opening_balances_paise"]["sbi_4101"].as_i64().unwrap()
    );
    assert_eq!(
        sbi.closing_balance_paise.unwrap().as_paise(),
        expected["closing_balances_paise"]["sbi_4101"].as_i64().unwrap()
    );

    // 2. ICICI CSV
    let icici_bytes = std::fs::read(fam.join("bank_statements/icici_savings_6303_fy2025_26.csv")).unwrap();
    let icici = extract_document("icici_savings_6303_fy2025_26.csv", &icici_bytes, None, 500).unwrap();
    assert_eq!(icici.detected_institution.as_deref(), Some("ICICI Bank"));
    assert_eq!(
        icici.closing_balance_paise.unwrap().as_paise(),
        expected["closing_balances_paise"]["icici_6303"].as_i64().unwrap()
    );

    // 3. Axis CSV (Dr/Cr marker)
    let axis_bytes = std::fs::read(fam.join("bank_statements/axis_savings_7404_fy2025_26.csv")).unwrap();
    let axis = extract_document("axis_savings_7404_fy2025_26.csv", &axis_bytes, None, 500).unwrap();
    assert_eq!(axis.detected_institution.as_deref(), Some("Axis Bank"));
    assert_eq!(
        axis.closing_balance_paise.unwrap().as_paise(),
        expected["closing_balances_paise"]["axis_7404"].as_i64().unwrap()
    );

    // 4. Real multi-page SBI PDF readable cleanly
    let sbi_pdf = std::fs::read(fam.join("bank_statements/sbi_savings_4101_fy2025_26.pdf")).unwrap();
    let sbi_pdf_doc = extract_document("sbi_savings_4101_fy2025_26.pdf", &sbi_pdf, None, 500).unwrap();
    assert!(sbi_pdf_doc.page_count >= 2);

    // 5. Real multi-sheet HDFC XLSX opens cleanly via calamine + zip-bomb guard
    let hdfc_xlsx = std::fs::read(fam.join("bank_statements/hdfc_savings_5202_fy2025_26.xlsx")).unwrap();
    let _hdfc_doc = extract_document("hdfc_savings_5202_fy2025_26.xlsx", &hdfc_xlsx, None, 500).unwrap();

    // 6. Real FD Receipt PDF matches independent quarterly compounding interest to exact paisa!
    let fd_bytes = std::fs::read(fam.join("fixed_deposits/sbi_fd_receipt_1001.pdf")).unwrap();
    let fd_doc = extract_document("sbi_fd_receipt_1001.pdf", &fd_bytes, None, 500).unwrap();
    assert_eq!(fd_doc.doc_kind, DocumentKind::FdReceipt);
    assert_eq!(fd_doc.fd_records.len(), 1);
    let fd_rec = &fd_doc.fd_records[0];
    let rust_int = expected_fd_interest(
        &FdEntry {
            fd_number: fd_rec.fd_number.clone().unwrap(),
            institution: "SBI".into(),
            principal_paise: fd_rec.principal_paise.unwrap(),
            interest_rate_bps: fd_rec.interest_rate_bps.unwrap(),
            start_date: fd_rec.start_date.unwrap(),
            maturity_date: fd_rec.maturity_date.unwrap(),
            status: FdStatus::Running,
            sources: vec![],
            actual_interest_paise: MoneyPaise::ZERO,
        },
        CompoundingMode::Quarterly,
    );
    assert_eq!(
        rust_int.as_paise(),
        expected["fixed_deposits_paise"]["fd_1001_quarterly_compound_interest_paise"]
            .as_i64()
            .unwrap()
    );

    // 7. Real FD Interest Certificate PDF
    let cert_bytes = std::fs::read(fam.join("interest_certs/sbi_interest_cert_fy2025_26.pdf")).unwrap();
    let cert_doc = extract_document("sbi_interest_cert_fy2025_26.pdf", &cert_bytes, None, 500).unwrap();
    assert_eq!(cert_doc.doc_kind, DocumentKind::FdInterestCertificate);
    assert_eq!(cert_doc.interest_certificates.len(), 1);

    // 8. Real CAMS CAS & Zerodha Tradebook CSVs
    let cams_bytes = std::fs::read(fam.join("mutual_funds/cams_cas_fy2025_26.csv")).unwrap();
    let cams = extract_document("cams_cas_fy2025_26.csv", &cams_bytes, None, 500).unwrap();
    assert_eq!(cams.doc_kind, DocumentKind::MutualFundCas);
    assert_eq!(cams.mutual_fund_entries.len(), 3);

    let eq_bytes = std::fs::read(fam.join("shares/zerodha_tradebook_fy2025_26.csv")).unwrap();
    let eq = extract_document("zerodha_tradebook_fy2025_26.csv", &eq_bytes, None, 500).unwrap();
    assert_eq!(eq.doc_kind, DocumentKind::ShareTradebook);
    assert_eq!(eq.share_entries.len(), 3);

    // 9. Edge-case fixtures handled safely without panics
    let edge = env_dir.join("edge-cases");
    assert!(extract_document("04_corrupted.pdf", &std::fs::read(edge.join("04_corrupted.pdf")).unwrap(), None, 500).is_err());
    assert!(extract_document("05_empty.pdf", &std::fs::read(edge.join("05_empty.pdf")).unwrap(), None, 500).is_err());
    assert!(extract_document("02_scanned_style_no_text.pdf", &std::fs::read(edge.join("02_scanned_style_no_text.pdf")).unwrap(), None, 500).is_err());
    assert!(extract_document("08_malformed.xlsx", &std::fs::read(edge.join("08_malformed.xlsx")).unwrap(), None, 500).is_err());
    assert!(extract_document("09_unsupported.xyz", &std::fs::read(edge.join("09_unsupported.xyz")).unwrap(), None, 500).is_err());
    assert!(extract_document("15_bad_encoding.csv", &std::fs::read(edge.join("15_bad_encoding.csv")).unwrap(), None, 500).is_err());

    // 10. Seed into isolated temp SQLCipher DB and verify profile separation
    let dir = tempdir().unwrap();
    let key = SecretKey::random();
    let mut store = EncryptedStore::open_encrypted(&dir.path().join("demo.db"), &key).unwrap();
    let (aarav, _) = store.create_profile("Aarav Sharma", "en").unwrap();
    let (meera, _) = store.create_profile("Meera Sharma", "hi").unwrap();
    store
        .create_account(
            &aarav.id,
            "State Bank of India",
            "Savings",
            &MaskedLast4::new("4101").unwrap(),
            AccountType::Savings,
            sbi.closing_balance_paise,
            RecordKind::Statement,
        )
        .unwrap();
    assert_eq!(store.list_accounts(&aarav.id).unwrap().len(), 1);
    assert_eq!(store.list_accounts(&meera.id).unwrap().len(), 0);
}
