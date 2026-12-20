//! FD consolidation, expected vs actual interest check, and renewal detection (FR-15, FR-16, FR-32, FR-64).

use chrono::NaiveDate;
use ps_domain::MoneyPaise;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FdStatus {
    Running,
    Matured,
    Renewed,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FdEntry {
    pub fd_number: String,
    pub institution: String,
    pub principal_paise: MoneyPaise,
    pub interest_rate_bps: u32,
    pub start_date: NaiveDate,
    pub maturity_date: NaiveDate,
    pub status: FdStatus,
    pub sources: Vec<String>,
    pub actual_interest_paise: MoneyPaise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FdFlagKind {
    InterestTooLow,
    InterestTooHigh,
    MissingInterest,
    RenewalDetected,
    MaturityMissingPayout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FdFlag {
    pub kind: FdFlagKind,
    pub fd_number: String,
    pub expected_paise: Option<MoneyPaise>,
    pub actual_paise: Option<MoneyPaise>,
    pub message: String,
}

/// Consolidate duplicate FD entries appearing across receipts, certificates, and manual entries.
pub fn consolidate_fds(entries: Vec<FdEntry>) -> Vec<FdEntry> {
    let mut map: HashMap<(String, String), FdEntry> = HashMap::new();
    for e in entries {
        let key = (e.institution.to_lowercase(), e.fd_number.to_lowercase());
        if let Some(existing) = map.get_mut(&key) {
            for s in e.sources {
                if !existing.sources.contains(&s) {
                    existing.sources.push(s);
                }
            }
            if e.actual_interest_paise.as_paise() > existing.actual_interest_paise.as_paise() {
                existing.actual_interest_paise = e.actual_interest_paise;
            }
        } else {
            map.insert(key, e);
        }
    }
    let mut out: Vec<FdEntry> = map.into_values().collect();
    out.sort_by_key(|f| f.maturity_date);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompoundingMode {
    Simple,
    /// Standard Indian bank cumulative FD compounding: quarterly (`n = 4`).
    Quarterly,
    /// Non-cumulative quarterly payout (`P * r / 4` per quarter).
    QuarterlyPayout,
    /// Non-cumulative monthly payout (simple monthly `P * r / 12` basis; banks may apply minor discounting).
    MonthlyPayout,
}

/// Compute exact simple annual/prorated FD interest using `Decimal` (never floats).
pub fn expected_simple_interest(fd: &FdEntry) -> MoneyPaise {
    let days = (fd.maturity_date - fd.start_date).num_days().max(0);
    let principal = Decimal::from(fd.principal_paise.as_paise());
    let rate = Decimal::from(fd.interest_rate_bps) / Decimal::from(10_000);
    let year_frac = Decimal::from(days) / Decimal::from(365);
    let expected = (principal * rate * year_frac).round();
    MoneyPaise(expected.to_i64().unwrap_or(0))
}

/// Compute exact FD interest across Indian bank conventions (DEF-006).
/// Rounding: half-up to nearest paisa (`Decimal::round`) only at final output.
pub fn expected_fd_interest(fd: &FdEntry, mode: CompoundingMode) -> MoneyPaise {
    match mode {
        CompoundingMode::Simple | CompoundingMode::QuarterlyPayout | CompoundingMode::MonthlyPayout => {
            expected_simple_interest(fd)
        }
        CompoundingMode::Quarterly => {
            let days = (fd.maturity_date - fd.start_date).num_days().max(0);
            let principal = Decimal::from(fd.principal_paise.as_paise());
            let annual_rate = Decimal::from(fd.interest_rate_bps) / Decimal::from(10_000);
            let quarter_rate = annual_rate / Decimal::from(4);

            let full_quarters = ((days * 4) / 365) as u32;
            let remaining_days = (days * 4) % 365; // in quarter-days (out of 365)

            let mut amount = principal;
            let factor = Decimal::ONE + quarter_rate;
            for _ in 0..full_quarters {
                amount *= factor;
            }
            if remaining_days > 0 {
                let partial_frac = Decimal::from(remaining_days) / Decimal::from(365);
                amount += amount * quarter_rate * partial_frac;
            }
            let interest = (amount - principal).round();
            MoneyPaise(interest.to_i64().unwrap_or(0))
        }
    }
}

/// Compute expected interest for premature FD closure with a contractual penalty (e.g. 100 bps = 1%).
pub fn premature_closure_interest(
    fd: &FdEntry,
    actual_closure_date: NaiveDate,
    penalty_bps: u32,
    mode: CompoundingMode,
) -> MoneyPaise {
    let mut adjusted = fd.clone();
    adjusted.maturity_date = actual_closure_date.max(fd.start_date);
    adjusted.interest_rate_bps = fd.interest_rate_bps.saturating_sub(penalty_bps);
    expected_fd_interest(&adjusted, mode)
}

/// Compute net FD interest credited after TDS deduction (exact integer paise).
pub fn net_interest_after_tds(gross_interest: MoneyPaise, tds_paise: MoneyPaise) -> MoneyPaise {
    MoneyPaise(gross_interest.as_paise() - tds_paise.as_paise())
}

/// Compare recorded FD interest against expected interest with configurable tolerance (bps).
pub fn check_fd_interest(fd: &FdEntry, tolerance_bps: u32) -> Option<FdFlag> {
    let expected = expected_simple_interest(fd);
    if expected.as_paise() == 0 {
        return None;
    }
    let actual = fd.actual_interest_paise;
    if actual.as_paise() == 0 {
        return Some(FdFlag {
            kind: FdFlagKind::MissingInterest,
            fd_number: fd.fd_number.clone(),
            expected_paise: Some(expected),
            actual_paise: Some(actual),
            message: format!("Expected {} interest for FD {}, none recorded.", expected.format_inr(), fd.fd_number),
        });
    }
    let diff = actual.as_paise() - expected.as_paise();
    let max_delta = (expected.as_paise() * tolerance_bps as i64) / 10_000;
    if diff < -max_delta {
        Some(FdFlag {
            kind: FdFlagKind::InterestTooLow,
            fd_number: fd.fd_number.clone(),
            expected_paise: Some(expected),
            actual_paise: Some(actual),
            message: format!("Recorded FD interest {} is below expected {}.", actual.format_inr(), expected.format_inr()),
        })
    } else if diff > max_delta {
        Some(FdFlag {
            kind: FdFlagKind::InterestTooHigh,
            fd_number: fd.fd_number.clone(),
            expected_paise: Some(expected),
            actual_paise: Some(actual),
            message: format!("Recorded FD interest {} is above expected {}.", actual.format_inr(), expected.format_inr()),
        })
    } else {
        None
    }
}

/// Detect whether a matured FD was renewed into a new FD at the same institution within `window_days`.
pub fn detect_renewals(fds: &mut [FdEntry], window_days: u32) -> Vec<FdFlag> {
    let mut flags = Vec::new();
    let snapshot = fds.to_vec();
    for fd in fds.iter_mut() {
        if fd.status != FdStatus::Matured {
            continue;
        }
        let renewed_into = snapshot.iter().find(|cand| {
            cand.fd_number != fd.fd_number
                && cand.institution.eq_ignore_ascii_case(&fd.institution)
                && (cand.start_date - fd.maturity_date).num_days().abs() <= window_days as i64
                && {
                    let p = fd.principal_paise.as_paise();
                    let cp = cand.principal_paise.as_paise();
                    p > 0 && ((cp - p).abs() * 100 / p) <= 15 // similar amount (±15% handles added interest)
                }
        });
        if let Some(new_fd) = renewed_into {
            fd.status = FdStatus::Renewed;
            flags.push(FdFlag {
                kind: FdFlagKind::RenewalDetected,
                fd_number: fd.fd_number.clone(),
                expected_paise: Some(fd.principal_paise),
                actual_paise: Some(new_fd.principal_paise),
                message: format!("FD {} appears renewed into {}.", fd.fd_number, new_fd.fd_number),
            });
        }
    }
    flags
}
