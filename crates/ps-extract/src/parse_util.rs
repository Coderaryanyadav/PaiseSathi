//! Indian date, Devanagari digit, rate, decimal, and amount parsing helpers.
//! Never uses floating-point arithmetic for monetary amounts.

use chrono::NaiveDate;
use ps_domain::MoneyPaise;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Convert Devanagari numerals (०-९) to ASCII digits (0-9).
pub fn normalize_digits(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '०' => '0',
            '१' => '1',
            '२' => '2',
            '३' => '3',
            '४' => '4',
            '५' => '5',
            '६' => '6',
            '७' => '7',
            '८' => '8',
            '९' => '9',
            other => other,
        })
        .collect()
}

/// Parse common Indian day-first and ISO dates without guessing ambiguous garbage.
pub fn parse_indian_date(raw: &str) -> Option<NaiveDate> {
    let s = normalize_digits(raw).trim().to_string();
    if s.is_empty() {
        return None;
    }
    const FORMATS: &[&str] = &[
        "%d/%m/%Y",
        "%d-%m-%Y",
        "%d.%m.%Y",
        "%d/%m/%y",
        "%d-%m-%y",
        "%d %b %Y",
        "%d-%b-%Y",
        "%d %B %Y",
        "%d-%B-%Y",
        "%Y-%m-%d",
    ];
    for fmt in FORMATS {
        if let Ok(d) = NaiveDate::parse_from_str(&s, fmt) {
            return Some(d);
        }
    }
    None
}

/// Parse an amount cell allowing optional `₹`, `Rs.`, commas, parentheses `(500.00)`,
/// or trailing/leading `Dr`/`Cr` marker. Returns `(MoneyPaise, Option<is_credit>)`.
pub fn parse_amount_with_drcr(raw: &str) -> Option<(MoneyPaise, Option<bool>)> {
    let normalized = normalize_digits(raw);
    let mut s = normalized.trim().to_string();
    if s.is_empty() || s == "-" || s == "--" {
        return None;
    }

    let mut is_credit: Option<bool> = None;
    let lower = s.to_lowercase();
    if lower.ends_with("cr") || lower.ends_with("cr.") {
        is_credit = Some(true);
        let idx = lower.rfind("cr").unwrap();
        s = s[..idx].trim().to_string();
    } else if lower.ends_with("dr") || lower.ends_with("dr.") {
        is_credit = Some(false);
        let idx = lower.rfind("dr").unwrap();
        s = s[..idx].trim().to_string();
    }

    // Strip common Indian currency prefixes.
    let s_clean = s
        .replace("Rs.", "")
        .replace("RS.", "")
        .replace("INR", "")
        .replace("₹", "")
        .trim()
        .to_string();

    let (paren_neg, core) = if s_clean.starts_with('(') && s_clean.ends_with(')') {
        (true, s_clean[1..s_clean.len() - 1].trim().to_string())
    } else {
        (false, s_clean)
    };

    let mut money = MoneyPaise::parse_inr(&core).ok()?;
    if paren_neg && money.as_paise() > 0 {
        money = -money;
    }
    if let Some(cr) = is_credit {
        let abs = money.as_paise().abs();
        money = MoneyPaise::from_paise(if cr { abs } else { -abs });
    }
    Some((money, is_credit))
}

/// Parse an interest rate string (e.g. "7.25%", "7.1") into basis points (`725`).
pub fn parse_rate_bps(raw: &str) -> Option<u32> {
    let cleaned = normalize_digits(raw)
        .replace('%', "")
        .replace("p.a.", "")
        .replace("pa", "")
        .trim()
        .to_string();
    let d = Decimal::from_str(&cleaned).ok()?;
    if d.is_sign_negative() {
        return None;
    }
    let bps = (d * Decimal::from(100)).round();
    bps.to_string().parse::<u32>().ok()
}

pub fn parse_decimal_strict(raw: &str) -> Option<Decimal> {
    let cleaned = normalize_digits(raw)
        .replace([',', '₹'], "")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        return None;
    }
    Decimal::from_str(&cleaned).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dates_and_devanagari() {
        assert_eq!(parse_indian_date("01/04/2025"), Some(NaiveDate::from_ymd_opt(2025, 4, 1).unwrap()));
        assert_eq!(parse_indian_date("15-Apr-2025"), Some(NaiveDate::from_ymd_opt(2025, 4, 15).unwrap()));
        assert_eq!(parse_indian_date("2025-04-01"), Some(NaiveDate::from_ymd_opt(2025, 4, 1).unwrap()));
        assert_eq!(parse_indian_date("०५/०१/२०२५"), Some(NaiveDate::from_ymd_opt(2025, 1, 5).unwrap()));
        assert_eq!(parse_indian_date("not-a-date"), None);
    }

    #[test]
    fn parses_amounts_with_drcr_and_parens() {
        let (m1, c1) = parse_amount_with_drcr("₹1,250.50 Cr").unwrap();
        assert_eq!(m1.as_paise(), 125_050);
        assert_eq!(c1, Some(true));

        let (m2, c2) = parse_amount_with_drcr("Rs. 500.00 Dr").unwrap();
        assert_eq!(m2.as_paise(), -50_000);
        assert_eq!(c2, Some(false));

        let (m3, _) = parse_amount_with_drcr("(1,000.25)").unwrap();
        assert_eq!(m3.as_paise(), -100_025);
    }

    #[test]
    fn parses_rate_bps_exact() {
        assert_eq!(parse_rate_bps("7.25%"), Some(725));
        assert_eq!(parse_rate_bps("6.5% p.a."), Some(650));
    }
}
