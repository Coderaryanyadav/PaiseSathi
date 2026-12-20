//! Core financial domain types for Paisa Saathi.
//!
//! Rules:
//! - Monetary amounts use signed 64-bit integer paise (`i64`). Never floats.
//! - Rates, NAVs, and share quantities use `rust_decimal::Decimal`.
//! - Account numbers are stored strictly as masked last 4 digits.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, Neg, Sub};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid amount: {0}")]
    InvalidAmount(String),
    #[error("arithmetic overflow")]
    Overflow,
    #[error("account last4 must be at most 4 ASCII digits")]
    InvalidLast4,
    #[error("invalid display name")]
    InvalidDisplayName,
}

/// Exact monetary value stored in signed paise (1 INR = 100 paise).
/// Range: approximately ±₹9.2 × 10^14.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MoneyPaise(pub i64);

impl MoneyPaise {
    pub const ZERO: Self = Self(0);

    pub const fn from_paise(paise: i64) -> Self {
        Self(paise)
    }

    pub fn from_rupees(rupees: i64) -> Result<Self, DomainError> {
        rupees.checked_mul(100).map(Self).ok_or(DomainError::Overflow)
    }

    /// Parse an Indian or standard decimal rupee string (e.g. "12,00,000.50", "-500", "₹1,250.75")
    /// into exact integer paise without ever passing through floating-point arithmetic.
    pub fn parse_inr(input: &str) -> Result<Self, DomainError> {
        let trimmed = input
            .trim()
            .replace(['₹', ',', '_', ' '], "");
        if trimmed.is_empty() {
            return Err(DomainError::InvalidAmount(input.to_string()));
        }

        let (neg, unsigned) = if let Some(rest) = trimmed.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix('+') {
            (false, rest)
        } else {
            (false, trimmed.as_str())
        };

        let mut parts = unsigned.split('.');
        let whole_str = parts.next().unwrap_or("");
        let frac_str = parts.next();
        if parts.next().is_some() || whole_str.is_empty() {
            return Err(DomainError::InvalidAmount(input.to_string()));
        }
        if !whole_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DomainError::InvalidAmount(input.to_string()));
        }

        let whole: i64 = whole_str
            .parse()
            .map_err(|_| DomainError::InvalidAmount(input.to_string()))?;

        let paise_part: i64 = match frac_str {
            None => 0,
            Some("") => 0,
            Some(f) => {
                if !f.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(DomainError::InvalidAmount(input.to_string()));
                }
                match f.len() {
                    1 => f.parse::<i64>().unwrap() * 10,
                    2 => f.parse::<i64>().unwrap(),
                    _ => return Err(DomainError::InvalidAmount(format!("more than 2 decimal places: {input}"))),
                }
            }
        };

        let total = whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(paise_part))
            .ok_or(DomainError::Overflow)?;
        Ok(Self(if neg { -total } else { total }))
    }

    pub const fn as_paise(self) -> i64 {
        self.0
    }

    pub const fn is_negative(self) -> bool {
        self.0 < 0
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, DomainError> {
        self.0.checked_add(rhs.0).map(Self).ok_or(DomainError::Overflow)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, DomainError> {
        self.0.checked_sub(rhs.0).map(Self).ok_or(DomainError::Overflow)
    }

    /// Format using Indian numbering system: e.g. `₹12,00,000` or `₹12,00,000.50`.
    pub fn format_inr(self) -> String {
        let abs = self.0.unsigned_abs();
        let rupees = abs / 100;
        let paise = abs % 100;
        let grouped = group_indian_digits(rupees);
        let sign = if self.0 < 0 { "-" } else { "" };
        if paise == 0 {
            format!("{sign}₹{grouped}")
        } else {
            format!("{sign}₹{grouped}.{paise:02}")
        }
    }
}

fn group_indian_digits(n: u64) -> String {
    let s = n.to_string();
    let len = s.len();
    if len <= 3 {
        return s;
    }
    let last_three = &s[len - 3..];
    let rest = &s[..len - 3];
    let mut chunks = Vec::new();
    let mut i = rest.len();
    while i > 2 {
        chunks.push(&rest[i - 2..i]);
        i -= 2;
    }
    if i > 0 {
        chunks.push(&rest[..i]);
    }
    chunks.reverse();
    format!("{},{last_three}", chunks.join(","))
}

impl Add for MoneyPaise {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0.checked_add(rhs.0).expect("MoneyPaise addition overflow"))
    }
}

impl Sub for MoneyPaise {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0.checked_sub(rhs.0).expect("MoneyPaise subtraction overflow"))
    }
}

impl Neg for MoneyPaise {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self(self.0.checked_neg().expect("MoneyPaise negation overflow"))
    }
}

impl fmt::Display for MoneyPaise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_inr())
    }
}

/// Format a date using Indian display convention: `1 Apr 2025`.
pub fn format_indian_date(date: NaiveDate) -> String {
    date.format("%-d %b %Y").to_string()
}

/// Validate and normalize account last-4 digits (NFR-2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MaskedLast4(String);

impl MaskedLast4 {
    pub fn new(raw: &str) -> Result<Self, DomainError> {
        let trimmed = raw.trim();
        if trimmed.len() > 4 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return Err(DomainError::InvalidLast4);
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn from_full_account_number(full: &str) -> Result<Self, DomainError> {
        let digits: String = full.chars().filter(|c| c.is_ascii_digit()).collect();
        let take = digits.len().min(4);
        Self::new(&digits[digits.len() - take..])
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::now_v7().to_string())
            }

            pub fn from_string(s: impl Into<String>) -> Self {
                Self(s.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

define_id!(ProfileId);
define_id!(AccountId);
define_id!(DocumentId);
define_id!(SourceRowId);
define_id!(TransactionId);
define_id!(AuditEventId);
define_id!(UndoGroupId);
define_id!(RuleId);

/// All asset classes listed in requirements (FR-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Savings,
    Current,
    Fd,
    Rd,
    PostOffice,
    Bond,
    MutualFund,
    Shares,
    Nps,
    Gold,
    PpfSukanya,
    Epf,
    Insurance,
    Loan,
    CreditCard,
    Other,
}

impl AccountType {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Savings => "savings",
            Self::Current => "current",
            Self::Fd => "fd",
            Self::Rd => "rd",
            Self::PostOffice => "post_office",
            Self::Bond => "bond",
            Self::MutualFund => "mutual_fund",
            Self::Shares => "shares",
            Self::Nps => "nps",
            Self::Gold => "gold",
            Self::PpfSukanya => "ppf_sukanya",
            Self::Epf => "epf",
            Self::Insurance => "insurance",
            Self::Loan => "loan",
            Self::CreditCard => "credit_card",
            Self::Other => "other",
        }
    }
}

/// Trust / provenance classification for every record (FR-71, NFR-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Statement,
    EnteredByYou,
    Estimate,
    ToVerify,
}

impl RecordKind {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Statement => "statement",
            Self::EnteredByYou => "entered_by_you",
            Self::Estimate => "estimate",
            Self::ToVerify => "to_verify",
        }
    }
}

/// User interface complexity mode (UX-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewMode {
    #[default]
    Simple,
    Detailed,
}

impl ViewMode {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Detailed => "detailed",
        }
    }

    pub fn from_db_str(s: &str) -> Self {
        match s {
            "detailed" => Self::Detailed,
            _ => Self::Simple,
        }
    }
}

/// Text size preference for senior citizen accessibility (UX-6, FR-56).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSize {
    Normal,
    #[default]
    Large,
    ExtraLarge,
}

impl TextSize {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Large => "large",
            Self::ExtraLarge => "extra_large",
        }
    }

    pub fn from_db_str(s: &str) -> Self {
        match s {
            "normal" => Self::Normal,
            "extra_large" => Self::ExtraLarge,
            _ => Self::Large,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: ProfileId,
    pub display_name: String,
    pub preferred_lang: String,
    pub view_mode: ViewMode,
    pub text_size: TextSize,
    pub created_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indian_currency_formatting() {
        assert_eq!(MoneyPaise::from_paise(0).format_inr(), "₹0");
        assert_eq!(MoneyPaise::from_paise(50_000).format_inr(), "₹500");
        assert_eq!(MoneyPaise::from_paise(120_000_000).format_inr(), "₹12,00,000");
        assert_eq!(MoneyPaise::from_paise(123_456_789).format_inr(), "₹12,34,567.89");
        assert_eq!(MoneyPaise::from_paise(-9_999_905).format_inr(), "-₹99,999.05");
    }

    #[test]
    fn exact_inr_parsing_without_floats() {
        assert_eq!(MoneyPaise::parse_inr("₹12,00,000").unwrap(), MoneyPaise(120_000_000));
        assert_eq!(MoneyPaise::parse_inr("1234.5").unwrap(), MoneyPaise(123_450));
        assert_eq!(MoneyPaise::parse_inr("-0.01").unwrap(), MoneyPaise(-1));
        assert_eq!(
            MoneyPaise::parse_inr("0.10").unwrap() + MoneyPaise::parse_inr("0.20").unwrap(),
            MoneyPaise::parse_inr("0.30").unwrap()
        );
        assert!(MoneyPaise::parse_inr("1.234").is_err());
        assert!(MoneyPaise::parse_inr("abc").is_err());
    }

    #[test]
    fn indian_date_formatting() {
        let d = NaiveDate::from_ymd_opt(2025, 4, 1).unwrap();
        assert_eq!(format_indian_date(d), "1 Apr 2025");
    }

    #[test]
    fn masks_account_numbers_to_last4() {
        assert_eq!(MaskedLast4::from_full_account_number("1234-5678-9012").unwrap().as_str(), "9012");
        assert_eq!(MaskedLast4::new("42").unwrap().as_str(), "42");
        assert!(MaskedLast4::new("12345").is_err());
    }
}
