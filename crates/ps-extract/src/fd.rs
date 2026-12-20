//! Fixed Deposit (FD) receipt and FD interest certificate extractors (FR-5).

use crate::model::{
    ExtractedFdRecord, ExtractedInterestCertificate, SourceProvenance, ValidationStatus,
};
use crate::parse_util::{parse_amount_with_drcr, parse_indian_date, parse_rate_bps};

/// Parse key-value or tabular FD receipt rows.
pub fn parse_fd_receipt(doc_name: &str, text: &str, fallback_inst: Option<String>) -> Vec<ExtractedFdRecord> {
    let mut rec = ExtractedFdRecord {
        fd_number: None,
        institution: fallback_inst,
        principal_paise: None,
        interest_rate_bps: None,
        start_date: None,
        maturity_date: None,
        maturity_amount_paise: None,
        interest_payout: None,
        provenance: SourceProvenance {
            document_name: doc_name.to_string(),
            page_num: 1,
            row_num: 1,
            original_text: text.lines().take(12).collect::<Vec<_>>().join(" | "),
            confidence_bps: 9000,
            validation_status: ValidationStatus::Valid,
        },
    };

    for line in text.lines() {
        if let Some((k, v)) = split_kv(line) {
            let kl = k.to_lowercase();
            let val = v.trim();
            if kl.contains("fd number") || kl.contains("deposit number") || kl.contains("receipt no") {
                rec.fd_number = Some(val.to_string());
            } else if kl.contains("institution") || kl.contains("bank") {
                rec.institution = Some(val.to_string());
            } else if kl.contains("principal") || kl.contains("deposit amount") || kl == "amount" {
                rec.principal_paise = parse_amount_with_drcr(val).map(|(m, _)| m);
            } else if kl.contains("rate") || kl.contains("interest %") {
                rec.interest_rate_bps = parse_rate_bps(val);
            } else if kl.contains("start date") || kl.contains("open date") || kl.contains("value date") {
                rec.start_date = parse_indian_date(val);
            } else if kl.contains("maturity date") {
                rec.maturity_date = parse_indian_date(val);
            } else if kl.contains("maturity amount") || kl.contains("maturity value") {
                rec.maturity_amount_paise = parse_amount_with_drcr(val).map(|(m, _)| m);
            } else if kl.contains("payout") || kl.contains("frequency") || kl.contains("interest paid to") {
                rec.interest_payout = Some(val.to_string());
            }
        }
    }

    if rec.principal_paise.is_none() || rec.maturity_date.is_none() {
        rec.provenance.validation_status = ValidationStatus::NeedsReview;
        rec.provenance.confidence_bps = 5500;
    }

    if rec.fd_number.is_some() || rec.principal_paise.is_some() {
        vec![rec]
    } else {
        vec![]
    }
}

/// Parse FD interest certificate (financial year, interest, TDS, institution).
pub fn parse_interest_certificate(
    doc_name: &str,
    text: &str,
    fallback_inst: Option<String>,
) -> Vec<ExtractedInterestCertificate> {
    let mut cert = ExtractedInterestCertificate {
        institution: fallback_inst,
        financial_year: None,
        interest_paise: None,
        tds_paise: None,
        provenance: SourceProvenance {
            document_name: doc_name.to_string(),
            page_num: 1,
            row_num: 1,
            original_text: text.lines().take(12).collect::<Vec<_>>().join(" | "),
            confidence_bps: 9000,
            validation_status: ValidationStatus::Valid,
        },
    };

    for line in text.lines() {
        if let Some((k, v)) = split_kv(line) {
            let kl = k.to_lowercase();
            let val = v.trim();
            if kl.contains("institution") || kl.contains("bank") {
                cert.institution = Some(val.to_string());
            } else if kl.contains("financial year") || kl == "fy" {
                cert.financial_year = Some(val.to_string());
            } else if kl.contains("tds") || kl.contains("tax deducted") {
                cert.tds_paise = parse_amount_with_drcr(val).map(|(m, _)| m);
            } else if kl.contains("interest") {
                cert.interest_paise = parse_amount_with_drcr(val).map(|(m, _)| m);
            }
        }
    }

    if cert.financial_year.is_none() || cert.interest_paise.is_none() {
        cert.provenance.validation_status = ValidationStatus::NeedsReview;
        cert.provenance.confidence_bps = 5500;
    }

    if cert.interest_paise.is_some() || cert.tds_paise.is_some() {
        vec![cert]
    } else {
        vec![]
    }
}

fn split_kv(line: &str) -> Option<(&str, &str)> {
    if let Some((k, v)) = line.split_once(':') {
        return Some((k.trim(), v.trim()));
    }
    if let Some((k, v)) = line.split_once('=') {
        return Some((k.trim(), v.trim()));
    }
    None
}
