//! Comprehensive Phase 2 integration tests covering Indian bank layouts,
//! FD receipts, interest certificates, CAMS/KFintech CAS, broker shares,
//! error isolation, pause/resume, duplicate fingerprints, and large files.

use chrono::NaiveDate;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use ps_domain::{AccountType, MoneyPaise};
use ps_extract::extract_document;
use ps_extract::file_readers::FileReadError;
use ps_extract::model::{DocumentKind, ValidationStatus};
use ps_ingest::{FileItemStatus, IngestionBatch};
use ps_rules::MatchingThresholds;
use std::collections::HashSet;

fn default_limits() -> MatchingThresholds {
    MatchingThresholds::from_json(include_str!("../../../packs/rules/built_in_defaults.json")).unwrap()
}

/// Helper to construct a tiny valid in-memory digital PDF containing `text`.
fn make_pdf(text: &str, empty: bool) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });

    let mut ops = Vec::new();
    if !empty {
        ops.push(Operation::new("BT", vec![]));
        ops.push(Operation::new("Tf", vec!["F1".into(), 12.into()]));
        ops.push(Operation::new("TL", vec![16.into()]));
        ops.push(Operation::new("Td", vec![50.into(), 750.into()]));
        for line in text.lines() {
            ops.push(Operation::new("Tj", vec![Object::string_literal(line)]));
            ops.push(Operation::new("T*", vec![]));
        }
        ops.push(Operation::new("ET", vec![]));
    }
    let content = Content { operations: ops };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
        "Resources" => resources_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
    });
    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

#[test]
fn bank_csv_separate_debit_credit_columns() {
    let csv = "\
State Bank of India - Savings Statement
Date,Narration,Ref No,Debit,Credit,Balance
01/04/2025,Opening Balance,,, ,50000.00
02/04/2025,Pension Credit,UTR1001,,25000.00,75000.00
05/04/2025,ATM Withdrawal,ATM99,500.00,,74500.00
05/04/2025,ATM Withdrawal,ATM100,500.00,,74000.00
06/04/2025,Closing Balance,,,,74000.00
";
    let doc = extract_document("sbi_savings.csv", csv.as_bytes(), None, 500).unwrap();
    assert_eq!(doc.detected_institution.as_deref(), Some("State Bank of India"));
    assert_eq!(doc.detected_account_type, AccountType::Savings);
    assert!(doc.account_type_is_guess);
    assert_eq!(doc.opening_balance_paise, Some(MoneyPaise::from_rupees(50_000).unwrap()));
    assert_eq!(doc.closing_balance_paise, Some(MoneyPaise::from_rupees(74_000).unwrap()));
    assert_eq!(doc.bank_transactions.len(), 3);
    assert_eq!(doc.bank_transactions[0].amount_paise, Some(MoneyPaise::from_rupees(25_000).unwrap()));
    assert_eq!(doc.bank_transactions[1].amount_paise, Some(MoneyPaise::from_rupees(-500).unwrap()));
    assert_eq!(doc.bank_transactions[2].amount_paise, Some(MoneyPaise::from_rupees(-500).unwrap()));
    assert_eq!(doc.bank_transactions[0].provenance.row_num, 3);
}

#[test]
fn bank_csv_single_amount_and_drcr_marker_and_ambiguity() {
    let csv = "\
HDFC Bank Account Statement
Txn Dt,Particulars,Amount,Dr/Cr,Balance
10-Apr-2025,Electricity Bill,1200.50,Dr,48799.50
12-Apr-2025,Dividend,300.00,Cr,49099.50
13-Apr-2025,Ambiguous Row,500.00,??,48599.50
14-Apr-2025,Negative Value,-250.00,,48349.50
";
    let doc = extract_document("hdfc.csv", csv.as_bytes(), None, 500).unwrap();
    assert_eq!(doc.bank_transactions.len(), 4);
    assert_eq!(doc.bank_transactions[0].amount_paise, Some(MoneyPaise(-120_050)));
    assert_eq!(doc.bank_transactions[1].amount_paise, Some(MoneyPaise(30_000)));
    assert_eq!(doc.bank_transactions[2].provenance.validation_status, ValidationStatus::NeedsReview);
    assert!(!doc.warnings.is_empty());
}

#[test]
fn bank_csv_hindi_headers_and_devanagari_digits() {
    let csv = "\
तारीख,विवरण,डेबिट,क्रेडिट,शेष
०१/०४/२०२५,पेंशन जमा,,३००००.००,८००००.००
०३/०४/२०२५,किराना खर्च,१५००.५०,,७८४९९.५०
";
    let doc = extract_document("bank_hi.csv", csv.as_bytes(), None, 500).unwrap();
    assert_eq!(doc.doc_kind, DocumentKind::BankStatement);
    assert_eq!(doc.bank_transactions.len(), 2);
    assert_eq!(doc.bank_transactions[0].txn_date, Some(NaiveDate::from_ymd_opt(2025, 4, 1).unwrap()));
    assert_eq!(doc.bank_transactions[0].amount_paise, Some(MoneyPaise(3_000_000)));
    assert_eq!(doc.bank_transactions[1].amount_paise, Some(MoneyPaise(-150_050)));
}

#[test]
fn missing_columns_and_malformed_spreadsheet_fail_gracefully() {
    let missing_cols = "Note,Comment\nhello,world\n";
    let doc = extract_document("mystery.csv", missing_cols.as_bytes(), None, 500).unwrap();
    assert!(!doc.warnings.is_empty());

    let corrupt_xlsx = b"not a real xlsx zip file";
    assert!(extract_document("broken.xlsx", corrupt_xlsx, None, 500).is_err());
}

#[test]
fn fd_receipt_and_interest_certificate_pdf() {
    let fd_pdf = make_pdf(
        "Fixed Deposit Receipt\nInstitution: HDFC Bank\nFD Number: FD9876\nPrincipal: Rs. 5,00,000.00\nRate: 7.25%\nStart Date: 01/04/2025\nMaturity Date: 01/04/2026\nMaturity Amount: Rs. 5,37,248.00\nPayout: Quarterly",
        false,
    );
    let doc = extract_document("hdfc_fd_receipt.pdf", &fd_pdf, None, 500).unwrap();
    assert_eq!(doc.doc_kind, DocumentKind::FdReceipt);
    assert_eq!(doc.fd_records.len(), 1);
    let fd = &doc.fd_records[0];
    assert_eq!(fd.fd_number.as_deref(), Some("FD9876"));
    assert_eq!(fd.principal_paise, Some(MoneyPaise(50_000_000)));
    assert_eq!(fd.interest_rate_bps, Some(725));
    assert_eq!(fd.maturity_amount_paise, Some(MoneyPaise(53_724_800)));

    let cert_pdf = make_pdf(
        "FD Interest Certificate\nBank: State Bank of India\nFinancial Year: 2024-25\nInterest: Rs. 42,500.00\nTDS: Rs. 4,250.00",
        false,
    );
    let cdoc = extract_document("sbi_interest_certificate.pdf", &cert_pdf, None, 500).unwrap();
    assert_eq!(cdoc.doc_kind, DocumentKind::FdInterestCertificate);
    assert_eq!(cdoc.interest_certificates.len(), 1);
    assert_eq!(cdoc.interest_certificates[0].financial_year.as_deref(), Some("2024-25"));
    assert_eq!(cdoc.interest_certificates[0].interest_paise, Some(MoneyPaise(4_250_000)));
    assert_eq!(cdoc.interest_certificates[0].tds_paise, Some(MoneyPaise(425_000)));
}

#[test]
fn mutual_fund_cas_and_share_tradebook() {
    let cas = "\
CAMS Consolidated Account Statement
Scheme,Type,Date,Units,NAV,Cost,Market Value
Nifty 50 Index Fund,Purchase,10/04/2025,100.500,150.25,15100.13,15200.00
Bluechip Fund,Dividend,20/04/2025,0,0,500.00,
";
    let doc = extract_document("cams_cas.csv", cas.as_bytes(), None, 500).unwrap();
    assert_eq!(doc.doc_kind, DocumentKind::MutualFundCas);
    assert_eq!(doc.mutual_fund_entries.len(), 2);
    assert_eq!(doc.mutual_fund_entries[0].entry_kind, "purchase");
    assert_eq!(doc.mutual_fund_entries[1].entry_kind, "dividend");

    let trades = "\
Zerodha Tradebook
Symbol,Trade Type,Trade Date,Qty,Price,Order ID
INFY,Buy,05/04/2025,10,1450.50,ORD123
TCS,Sell,08/04/2025,5,3900.00,ORD124
";
    let sdoc = extract_document("zerodha_tradebook.csv", trades.as_bytes(), None, 500).unwrap();
    assert_eq!(sdoc.doc_kind, DocumentKind::ShareTradebook);
    assert_eq!(sdoc.share_entries.len(), 2);
    assert_eq!(sdoc.share_entries[0].symbol, "INFY");
    assert_eq!(sdoc.share_entries[1].entry_kind, "sell");
}

#[test]
fn empty_and_corrupt_pdfs_are_rejected_cleanly() {
    let empty_pdf = make_pdf("", true);
    assert!(matches!(
        extract_document("empty.pdf", &empty_pdf, None, 500),
        Err(FileReadError::EmptyFile)
    ));
    assert!(matches!(
        extract_document("corrupt.pdf", b"%PDF-broken-garbage", None, 500),
        Err(FileReadError::Corrupt(_))
    ));
}

#[test]
fn batch_isolates_errors_skips_duplicates_and_supports_pause_resume() {
    let good_csv = b"Date,Description,Amount,Balance\n01/04/2025,Salary,50000,50000\n".to_vec();
    let files = vec![
        ("good1.csv".into(), good_csv.clone()),
        ("corrupt.pdf".into(), b"not-a-pdf".to_vec()),
        ("good1_copy.csv".into(), good_csv),
        ("good2.csv".into(), b"Date,Description,Amount,Balance\n02/04/2025,Tea,-50,49950\n".to_vec()),
    ];

    let mut batch = IngestionBatch::new(files, HashSet::new(), default_limits()).unwrap();
    assert!(batch.process_next()); // good1.csv
    batch.pause();
    assert!(!batch.process_next()); // paused — no work done
    batch.resume();
    batch.process_all();

    assert_eq!(batch.items[0].status, FileItemStatus::NeedsReview);
    assert!(matches!(batch.items[1].status, FileItemStatus::Error { .. }));
    assert!(matches!(batch.items[2].status, FileItemStatus::Duplicate { .. }));
    assert_eq!(batch.items[3].status, FileItemStatus::NeedsReview);

    let prog = batch.progress();
    assert_eq!(prog.total, 4);
    assert_eq!(prog.processed, 4);
    assert_eq!(prog.duplicates, 1);
    assert_eq!(prog.errors, 1);
}

#[test]
fn large_csv_parses_1000_rows_accurately() {
    let mut buf = String::from("Date,Description,Debit,Credit,Balance\n");
    let mut bal = 100_000i64;
    for i in 1..=1000 {
        bal -= 10;
        buf.push_str(&format!("01/04/2025,Item {i},10.00,,{bal}.00\n"));
    }
    let doc = extract_document("large_bank.csv", buf.as_bytes(), None, 500).unwrap();
    assert_eq!(doc.bank_transactions.len(), 1000);
    assert_eq!(doc.closing_balance_paise, Some(MoneyPaise::from_rupees(90_000).unwrap()));
}
