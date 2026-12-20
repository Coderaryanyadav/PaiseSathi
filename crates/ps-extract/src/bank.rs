//! Bank statement tabular extractor (FR-2).
//!
//! Handles:
//! - Single amount column (with optional negative values or Dr/Cr markers)
//! - Separate Debit and Credit columns
//! - Separate Amount + Dr/Cr indicator column
//! - Day-first dates (`DD/MM/YYYY`, `DD-MM-YYYY`, `DD MMM YYYY`, `YYYY-MM-DD`)
//! - English and Hindi column headers
//! - Opening/closing balance rows, running balances, and reference numbers.

use crate::model::{ExtractedBankTxn, SourceProvenance, ValidationStatus};
use crate::parse_util::{parse_amount_with_drcr, parse_indian_date};
use chrono::NaiveDate;
use ps_domain::MoneyPaise;

#[derive(Debug, Default)]
struct ColumnMap {
    date: Option<usize>,
    desc: Option<usize>,
    ref_no: Option<usize>,
    debit: Option<usize>,
    credit: Option<usize>,
    amount: Option<usize>,
    drcr: Option<usize>,
    balance: Option<usize>,
}

#[derive(Debug, Default)]
pub struct BankParseOutput {
    pub transactions: Vec<ExtractedBankTxn>,
    pub opening_balance: Option<MoneyPaise>,
    pub closing_balance: Option<MoneyPaise>,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    pub warnings: Vec<String>,
}

fn map_columns(headers: &[String]) -> ColumnMap {
    let mut m = ColumnMap::default();
    for (idx, raw) in headers.iter().enumerate() {
        let h = raw.trim().to_lowercase();
        if m.date.is_none()
            && (h.contains("date") || h.contains("txn dt") || h.contains("तारीख") || h.contains("दिनांक"))
        {
            m.date = Some(idx);
        } else if m.ref_no.is_none()
            && (h.contains("ref") || h.contains("utr") || h.contains("cheque") || h.contains("chq") || h.contains("संदर्भ"))
        {
            m.ref_no = Some(idx);
        } else if m.desc.is_none()
            && (h.contains("desc")
                || h.contains("narration")
                || h.contains("particular")
                || h.contains("details")
                || h.contains("विवरण"))
        {
            m.desc = Some(idx);
        } else if m.debit.is_none()
            && (h.contains("debit") || h.contains("withdrawal") || h == "dr" || h.contains("डेबिट") || h.contains("निकासी"))
        {
            m.debit = Some(idx);
        } else if m.credit.is_none()
            && (h.contains("credit") || h.contains("deposit") || h == "cr" || h.contains("क्रेडिट") || h.contains("जमा"))
        {
            m.credit = Some(idx);
        } else if m.drcr.is_none() && (h == "dr/cr" || h == "cr/dr" || h == "type" || h == "indicator") {
            m.drcr = Some(idx);
        } else if m.amount.is_none() && (h.contains("amount") || h.contains("amt") || h.contains("राशि")) {
            m.amount = Some(idx);
        } else if m.balance.is_none()
            && (h.contains("balance") || h.contains("bal") || h.contains("बैलेंस") || h.contains("शेष"))
        {
            m.balance = Some(idx);
        }
    }
    m
}

pub fn parse_bank_rows(doc_name: &str, page_num: usize, headers: &[String], rows: &[Vec<String>]) -> BankParseOutput {
    let mut out = BankParseOutput::default();
    let cols = map_columns(headers);

    if cols.date.is_none() {
        out.warnings.push("Missing date column; rows marked for manual review.".into());
    }
    if cols.amount.is_none() && cols.debit.is_none() && cols.credit.is_none() {
        out.warnings.push("Missing amount / debit / credit columns.".into());
        return out;
    }

    for (i, row) in rows.iter().enumerate() {
        let row_num = i + 2; // 1-based accounting for header row
        let raw_line = row.join(" | ");
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }

        let desc = cols
            .desc
            .and_then(|c| row.get(c))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let desc_lower = desc.to_lowercase();

        let balance = cols
            .balance
            .and_then(|c| row.get(c))
            .and_then(|s| parse_amount_with_drcr(s))
            .map(|(m, _)| m);

        // Capture opening/closing summary rows instead of treating them as transactions.
        if desc_lower.contains("opening balance") || desc_lower.contains("प्रारंभिक शेष") {
            if let Some(b) = balance {
                out.opening_balance = Some(b);
                continue;
            }
        }
        if desc_lower.contains("closing balance") || desc_lower.contains("अंतिम शेष") {
            if let Some(b) = balance {
                out.closing_balance = Some(b);
                continue;
            }
        }

        let txn_date = cols
            .date
            .and_then(|c| row.get(c))
            .and_then(|s| parse_indian_date(s));

        let ref_no = cols
            .ref_no
            .and_then(|c| row.get(c))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let mut status = ValidationStatus::Valid;
        let mut confidence: u16 = 9500;

        let amount_paise = match (cols.debit, cols.credit, cols.amount) {
            (Some(dc), Some(cc), _) => {
                let dr = row.get(dc).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
                let cr = row.get(cc).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
                match (dr, cr) {
                    (Some(d), None) => Some(MoneyPaise::from_paise(-d.as_paise().abs())),
                    (None, Some(c)) => Some(MoneyPaise::from_paise(c.as_paise().abs())),
                    (Some(d), Some(c)) if d.as_paise() == 0 && c.as_paise() != 0 => {
                        Some(MoneyPaise::from_paise(c.as_paise().abs()))
                    }
                    (Some(d), Some(c)) if c.as_paise() == 0 && d.as_paise() != 0 => {
                        Some(MoneyPaise::from_paise(-d.as_paise().abs()))
                    }
                    (Some(_), Some(_)) => {
                        status = ValidationStatus::NeedsReview;
                        confidence = 4000;
                        out.warnings.push(format!("Row {row_num}: both debit and credit populated (ambiguous)."));
                        None
                    }
                    (None, None) => {
                        status = ValidationStatus::NeedsReview;
                        confidence = 3000;
                        None
                    }
                }
            }
            (_, _, Some(ac)) => {
                let raw_amt = row.get(ac).map(|s| s.as_str()).unwrap_or("");
                match parse_amount_with_drcr(raw_amt) {
                    Some((mut amt, inline_cr)) => {
                        if inline_cr.is_none() {
                            if let Some(drcr_col) = cols.drcr {
                                let marker = row.get(drcr_col).map(|s| s.trim().to_lowercase()).unwrap_or_default();
                                if marker.starts_with("dr") || marker == "d" || marker == "debit" {
                                    amt = MoneyPaise::from_paise(-amt.as_paise().abs());
                                } else if marker.starts_with("cr") || marker == "c" || marker == "credit" {
                                    amt = MoneyPaise::from_paise(amt.as_paise().abs());
                                } else {
                                    status = ValidationStatus::NeedsReview;
                                    confidence = 5000;
                                    out.warnings.push(format!("Row {row_num}: ambiguous Dr/Cr marker '{marker}'."));
                                }
                            }
                        }
                        Some(amt)
                    }
                    None => {
                        status = ValidationStatus::NeedsReview;
                        confidence = 3000;
                        None
                    }
                }
            }
            _ => None,
        };

        if txn_date.is_none() {
            status = ValidationStatus::NeedsReview;
            confidence = confidence.min(4500);
        }

        if let Some(d) = txn_date {
            out.period_start = Some(match out.period_start {
                None => d,
                Some(prev) => prev.min(d),
            });
            out.period_end = Some(match out.period_end {
                None => d,
                Some(prev) => prev.max(d),
            });
        }

        if out.opening_balance.is_none() {
            if let (Some(bal), Some(amt)) = (balance, amount_paise) {
                if let Ok(derived_open) = bal.checked_sub(amt) {
                    out.opening_balance = Some(derived_open);
                }
            }
        }
        if balance.is_some() {
            out.closing_balance = balance;
        }

        out.transactions.push(ExtractedBankTxn {
            txn_date,
            description: desc,
            amount_paise,
            running_balance_paise: balance,
            reference_no: ref_no,
            provenance: SourceProvenance {
                document_name: doc_name.to_string(),
                page_num,
                row_num,
                original_text: raw_line,
                confidence_bps: confidence,
                validation_status: status,
            },
        });
    }

    out
}
