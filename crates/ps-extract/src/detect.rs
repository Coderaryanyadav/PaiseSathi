//! Deterministic account type and document kind detection (FR-10–FR-12).
//! Priority: heading text → filename → row pattern.
//! Every detection is marked as a guess until the user confirms it.

use crate::model::DocumentKind;
use ps_domain::AccountType;

pub struct DetectionResult {
    pub doc_kind: DocumentKind,
    pub account_type: AccountType,
    pub institution: Option<String>,
}

const KNOWN_INSTITUTIONS: &[(&str, &str)] = &[
    ("state bank of india", "State Bank of India"),
    ("sbi", "State Bank of India"),
    ("hdfc", "HDFC Bank"),
    ("icici", "ICICI Bank"),
    ("axis bank", "Axis Bank"),
    ("kotak", "Kotak Mahindra Bank"),
    ("bank of baroda", "Bank of Baroda"),
    ("punjab national", "Punjab National Bank"),
    ("pnb", "Punjab National Bank"),
    ("canara bank", "Canara Bank"),
    ("idfc first", "IDFC FIRST Bank"),
    ("idfc", "IDFC FIRST Bank"),
    ("union bank", "Union Bank of India"),
    ("cams", "CAMS"),
    ("kfintech", "KFintech"),
    ("zerodha", "Zerodha"),
    ("groww", "Groww"),
    ("post office", "India Post"),
];

pub fn detect_institution(text: &str, filename: &str) -> Option<String> {
    let h = text.to_lowercase();
    for (kw, name) in KNOWN_INSTITUTIONS {
        if h.contains(kw) {
            return Some((*name).to_string());
        }
    }
    let f = filename.to_lowercase();
    for (kw, name) in KNOWN_INSTITUTIONS {
        if f.contains(kw) {
            return Some((*name).to_string());
        }
    }
    None
}

pub fn detect_kind_and_type(heading_text: &str, filename: &str, headers_lower: &[String]) -> DetectionResult {
    let institution = detect_institution(heading_text, filename);
    let h = heading_text.to_lowercase();
    let f = filename.to_lowercase();

    // 1. Heading check (highest priority)
    if let Some((dk, at)) = match_keywords(&h) {
        return DetectionResult {
            doc_kind: dk,
            account_type: at,
            institution,
        };
    }

    // 2. Filename check
    if let Some((dk, at)) = match_keywords(&f) {
        return DetectionResult {
            doc_kind: dk,
            account_type: at,
            institution,
        };
    }

    // 3. Row/header pattern check
    let joined = headers_lower.join(" ");
    if joined.contains("scheme") && (joined.contains("nav") || joined.contains("units")) {
        return DetectionResult {
            doc_kind: DocumentKind::MutualFundCas,
            account_type: AccountType::MutualFund,
            institution,
        };
    }
    if joined.contains("symbol") && joined.contains("qty") && joined.contains("price") {
        return DetectionResult {
            doc_kind: DocumentKind::ShareTradebook,
            account_type: AccountType::Shares,
            institution,
        };
    }
    if joined.contains("financial year") && joined.contains("tds") {
        return DetectionResult {
            doc_kind: DocumentKind::FdInterestCertificate,
            account_type: AccountType::Fd,
            institution,
        };
    }
    if joined.contains("fd number") || joined.contains("maturity") {
        return DetectionResult {
            doc_kind: DocumentKind::FdReceipt,
            account_type: AccountType::Fd,
            institution,
        };
    }
    if joined.contains("debit")
        || joined.contains("credit")
        || joined.contains("balance")
        || joined.contains("amount")
        || joined.contains("डेबिट")
        || joined.contains("क्रेडिट")
        || joined.contains("राशि")
    {
        return DetectionResult {
            doc_kind: DocumentKind::BankStatement,
            account_type: AccountType::Savings,
            institution,
        };
    }

    DetectionResult {
        doc_kind: DocumentKind::Unknown,
        account_type: AccountType::Other,
        institution,
    }
}

fn match_keywords(s: &str) -> Option<(DocumentKind, AccountType)> {
    if s.contains("interest certificate") || s.contains("tds certificate") || s.contains("ब्याज प्रमाण") {
        return Some((DocumentKind::FdInterestCertificate, AccountType::Fd));
    }
    if s.contains("fd receipt") || s.contains("fixed deposit") || s.contains("term deposit") || s.contains("सावधि जमा") {
        return Some((DocumentKind::FdReceipt, AccountType::Fd));
    }
    if s.contains("consolidated account statement") || s.contains("cams") || s.contains("kfintech") || s.contains("mutual fund") {
        return Some((DocumentKind::MutualFundCas, AccountType::MutualFund));
    }
    if s.contains("tradebook") || s.contains("trade book") {
        return Some((DocumentKind::ShareTradebook, AccountType::Shares));
    }
    if s.contains("holdings") && (s.contains("demat") || s.contains("equity") || s.contains("share") || s.contains("broker")) {
        return Some((DocumentKind::ShareHoldings, AccountType::Shares));
    }
    if s.contains("credit card") {
        return Some((DocumentKind::BankStatement, AccountType::CreditCard));
    }
    if s.contains("loan statement") || s.contains("home loan") {
        return Some((DocumentKind::BankStatement, AccountType::Loan));
    }
    if s.contains("current account") {
        return Some((DocumentKind::BankStatement, AccountType::Current));
    }
    if s.contains("savings") || s.contains("bank statement") || s.contains("account statement") {
        return Some((DocumentKind::BankStatement, AccountType::Savings));
    }
    None
}
