//! Deterministic rules infrastructure (FR-40–FR-44).
//!
//! Phase 1 establishes the typed schema, defaults loader, and validation.
//! Full user-editable rule screens ship in Phase 1b.

pub mod engine;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RuleError {
    #[error("invalid rule JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid threshold value: {0}")]
    InvalidThreshold(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchingThresholds {
    pub transfer_window_days: u32,
    pub fd_renewal_window_days: u32,
    pub interest_tolerance_bps: u32,
    pub stale_statement_days: u32,
    pub reminder_lead_days: u32,
    pub auto_match_score_bps: u32,
    pub ask_match_score_bps: u32,
    pub max_profiles: u32,
    pub max_docs_per_profile: u32,
    pub max_storage_mb_per_profile: u32,
    pub max_files_per_batch: u32,
    pub max_batch_mb: u32,
    pub max_file_mb: u32,
    pub max_pages_per_file: u32,
}

impl MatchingThresholds {
    pub fn from_json(raw: &str) -> Result<Self, RuleError> {
        let cfg: Self = serde_json::from_str(raw)?;
        if cfg.ask_match_score_bps >= cfg.auto_match_score_bps {
            return Err(RuleError::InvalidThreshold(
                "ask_match_score_bps must be lower than auto_match_score_bps".into(),
            ));
        }
        if cfg.stale_statement_days == 0 {
            return Err(RuleError::InvalidThreshold(
                "stale_statement_days must be greater than zero".into(),
            ));
        }
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_valid_defaults_and_rejects_inverted_thresholds() {
        let raw = include_str!("../../../packs/rules/built_in_defaults.json");
        let cfg = MatchingThresholds::from_json(raw).unwrap();
        assert_eq!(cfg.stale_statement_days, 45);
        assert_eq!(cfg.fd_renewal_window_days, 7);

        let bad = raw.replace("\"ask_match_score_bps\": 6000", "\"ask_match_score_bps\": 9500");
        assert!(MatchingThresholds::from_json(&bad).is_err());
    }
}
