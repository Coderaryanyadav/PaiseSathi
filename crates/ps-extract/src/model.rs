//! Common normalized extraction format preserving full source provenance.
//!
//! Never silently invents missing fields: absent values remain `None` and
//! trigger warnings / `NeedsReview` validation status.

use chrono::NaiveDate;
use ps_domain::{AccountType, MoneyPaise};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    Valid,
    Warning,
    NeedsReview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    BankStatement,
    FdReceipt,
    FdInterestCertificate,
    MutualFundCas,
    ShareTradebook,
    ShareHoldings,
    Unknown,
}

/// Exact origin of an extracted value inside its source document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceProvenance {
    pub document_name: String,
    pub page_num: usize,
    pub row_num: usize,
    pub original_text: String,
    /// Confidence in basis points (0..=10000).
    pub confidence_bps: u16,
    pub validation_status: ValidationStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedBankTxn {
    pub txn_date: Option<NaiveDate>,
    pub description: String,
    pub amount_paise: Option<MoneyPaise>,
    pub running_balance_paise: Option<MoneyPaise>,
    pub reference_no: Option<String>,
    pub provenance: SourceProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedFdRecord {
    pub fd_number: Option<String>,
    pub institution: Option<String>,
    pub principal_paise: Option<MoneyPaise>,
    pub interest_rate_bps: Option<u32>,
    pub start_date: Option<NaiveDate>,
    pub maturity_date: Option<NaiveDate>,
    pub maturity_amount_paise: Option<MoneyPaise>,
    pub interest_payout: Option<String>,
    pub provenance: SourceProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedInterestCertificate {
    pub institution: Option<String>,
    pub financial_year: Option<String>,
    pub interest_paise: Option<MoneyPaise>,
    pub tds_paise: Option<MoneyPaise>,
    pub provenance: SourceProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedMutualFundEntry {
    pub scheme_name: String,
    pub rta: Option<String>, // "CAMS" | "KFintech"
    pub entry_kind: String,  // "purchase" | "redemption" | "dividend" | "holding"
    pub txn_date: Option<NaiveDate>,
    pub units: Option<Decimal>,
    pub nav: Option<Decimal>,
    pub cost_paise: Option<MoneyPaise>,
    pub market_value_paise: Option<MoneyPaise>,
    pub provenance: SourceProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedShareEntry {
    pub symbol: String,
    pub entry_kind: String, // "buy" | "sell" | "holding"
    pub trade_date: Option<NaiveDate>,
    pub quantity: Option<Decimal>,
    pub price: Option<Decimal>,
    pub cost_paise: Option<MoneyPaise>,
    pub current_value_paise: Option<MoneyPaise>,
    pub reference_no: Option<String>,
    pub provenance: SourceProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedDocument {
    pub filename: String,
    pub sha256_hex: String,
    pub byte_size: usize,
    pub page_count: usize,
    pub doc_kind: DocumentKind,
    pub detected_institution: Option<String>,
    pub detected_account_name: Option<String>,
    pub detected_account_type: AccountType,
    /// Always `true` until the user explicitly confirms (FR-12).
    pub account_type_is_guess: bool,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub opening_balance_paise: Option<MoneyPaise>,
    pub closing_balance_paise: Option<MoneyPaise>,
    pub bank_transactions: Vec<ExtractedBankTxn>,
    pub fd_records: Vec<ExtractedFdRecord>,
    pub interest_certificates: Vec<ExtractedInterestCertificate>,
    pub mutual_fund_entries: Vec<ExtractedMutualFundEntry>,
    pub share_entries: Vec<ExtractedShareEntry>,
    pub warnings: Vec<String>,
}

impl ExtractedDocument {
    pub fn record_count(&self) -> usize {
        self.bank_transactions.len()
            + self.fd_records.len()
            + self.interest_certificates.len()
            + self.mutual_fund_entries.len()
            + self.share_entries.len()
    }
}
