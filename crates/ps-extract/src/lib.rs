//! Unified offline document extraction engine for Paisa Saathi (Phase 2).

pub mod bank;
pub mod detect;
pub mod fd;
pub mod file_readers;
pub mod investments;
pub mod model;
pub mod parse_util;

use crate::detect::detect_kind_and_type;
use crate::file_readers::{read_csv, read_pdf_text, read_spreadsheet, FileReadError};
use crate::model::{DocumentKind, ExtractedDocument};
use ps_security::sha256_hex;

/// Extract a single file in memory into the common normalized format with full provenance.
pub fn extract_document(
    filename: &str,
    bytes: &[u8],
    password: Option<&str>,
    max_pages: usize,
) -> Result<ExtractedDocument, FileReadError> {
    let sha = sha256_hex(bytes);
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "csv" => {
            let tab = read_csv(bytes)?;
            Ok(build_from_table(filename, sha, bytes.len(), tab))
        }
        "xls" | "xlsx" => {
            let tab = read_spreadsheet(bytes)?;
            Ok(build_from_table(filename, sha, bytes.len(), tab))
        }
        "pdf" => {
            let (text, page_count) = read_pdf_text(bytes, password, max_pages)?;
            Ok(build_from_pdf_text(filename, sha, bytes.len(), page_count, &text))
        }
        other => Err(FileReadError::UnsupportedExtension(other.to_string())),
    }
}

fn build_from_table(
    filename: &str,
    sha256_hex: String,
    byte_size: usize,
    tab: file_readers::TabularData,
) -> ExtractedDocument {
    let headers_lower: Vec<String> = tab.headers.iter().map(|h| h.to_lowercase()).collect();
    let det = detect_kind_and_type(&tab.heading_text, filename, &headers_lower);

    let mut doc = ExtractedDocument {
        filename: filename.to_string(),
        sha256_hex,
        byte_size,
        page_count: tab.page_count,
        doc_kind: det.doc_kind,
        detected_institution: det.institution.clone(),
        detected_account_name: None,
        detected_account_type: det.account_type,
        account_type_is_guess: true,
        period_start: None,
        period_end: None,
        opening_balance_paise: None,
        closing_balance_paise: None,
        bank_transactions: Vec::new(),
        fd_records: Vec::new(),
        interest_certificates: Vec::new(),
        mutual_fund_entries: Vec::new(),
        share_entries: Vec::new(),
        warnings: Vec::new(),
    };

    match det.doc_kind {
        DocumentKind::MutualFundCas => {
            let (entries, mut warns) =
                investments::parse_mutual_fund_rows(filename, 1, det.institution, &tab.headers, &tab.rows);
            doc.mutual_fund_entries = entries;
            doc.warnings.append(&mut warns);
        }
        DocumentKind::ShareTradebook | DocumentKind::ShareHoldings => {
            let is_holdings = det.doc_kind == DocumentKind::ShareHoldings;
            let (entries, mut warns) =
                investments::parse_share_rows(filename, 1, is_holdings, &tab.headers, &tab.rows);
            doc.share_entries = entries;
            doc.warnings.append(&mut warns);
        }
        DocumentKind::FdReceipt => {
            let joined = tab
                .rows
                .iter()
                .map(|r| r.join(": "))
                .collect::<Vec<_>>()
                .join("\n");
            doc.fd_records = fd::parse_fd_receipt(filename, &joined, det.institution);
        }
        DocumentKind::FdInterestCertificate => {
            let joined = tab
                .rows
                .iter()
                .map(|r| r.join(": "))
                .collect::<Vec<_>>()
                .join("\n");
            doc.interest_certificates = fd::parse_interest_certificate(filename, &joined, det.institution);
        }
        _ => {
            let parsed = bank::parse_bank_rows(filename, 1, &tab.headers, &tab.rows);
            doc.bank_transactions = parsed.transactions;
            doc.opening_balance_paise = parsed.opening_balance;
            doc.closing_balance_paise = parsed.closing_balance;
            doc.period_start = parsed.period_start;
            doc.period_end = parsed.period_end;
            doc.warnings = parsed.warnings;
        }
    }

    doc
}

fn build_from_pdf_text(
    filename: &str,
    sha256_hex: String,
    byte_size: usize,
    page_count: usize,
    text: &str,
) -> ExtractedDocument {
    let det = detect_kind_and_type(text, filename, &[]);
    let mut doc = ExtractedDocument {
        filename: filename.to_string(),
        sha256_hex,
        byte_size,
        page_count,
        doc_kind: det.doc_kind,
        detected_institution: det.institution.clone(),
        detected_account_name: None,
        detected_account_type: det.account_type,
        account_type_is_guess: true,
        period_start: None,
        period_end: None,
        opening_balance_paise: None,
        closing_balance_paise: None,
        bank_transactions: Vec::new(),
        fd_records: Vec::new(),
        interest_certificates: Vec::new(),
        mutual_fund_entries: Vec::new(),
        share_entries: Vec::new(),
        warnings: Vec::new(),
    };

    match det.doc_kind {
        DocumentKind::FdReceipt => {
            doc.fd_records = fd::parse_fd_receipt(filename, text, det.institution);
        }
        DocumentKind::FdInterestCertificate => {
            doc.interest_certificates = fd::parse_interest_certificate(filename, text, det.institution);
        }
        _ => {
            doc.warnings.push(
                "PDF text extracted; verify layout/fields carefully before confirming.".into(),
            );
        }
    }

    doc
}
