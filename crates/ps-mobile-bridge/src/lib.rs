//! Platform-neutral mobile bridge for Android & iOS (FR-53, FR-54).
//!
//! Reuses the EXACT same `ps-domain`, `ps-calc`, `ps-query`, `ps-family`,
//! and `ps-security` crates — zero rewritten financial calculations.

pub mod ffi;

use ps_calc::kpi::{compute_predefined_kpis, KpiInput};
use ps_domain::MoneyPaise;
use ps_family::transfer::{export_encrypted_bundle, import_encrypted_bundle, EncryptedTransferBundle};
use ps_security::sha256_hex;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MOBILE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum MobileBridgeError {
    #[error("transfer integrity checksum mismatch")]
    IntegrityMismatch,
    #[error("incompatible transfer schema version {found} (expected {MOBILE_SCHEMA_VERSION})")]
    IncompatibleSchema { found: u32 },
    #[error("transfer passphrase or decryption failed: {0}")]
    Crypto(String),
    #[error("profile mismatch: cannot import into another profile")]
    ProfileMismatch,
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Phase 2 Mobile capacity limits from requirements PDF (pp. 19–20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileLimits {
    pub max_profiles: u32,
    pub max_docs_per_profile: u32,
    pub max_storage_mb_per_profile: u32,
    pub max_files_per_batch: u32,
    pub max_batch_mb: u32,
    pub max_file_mb: u32,
    pub max_pages_per_file: u32,
    pub max_txns_per_profile: u32,
}

impl Default for MobileLimits {
    fn default() -> Self {
        Self {
            max_profiles: 6,
            max_docs_per_profile: 300,
            max_storage_mb_per_profile: 150,
            max_files_per_batch: 20,
            max_batch_mb: 50,
            max_file_mb: 25,
            max_pages_per_file: 300,
            max_txns_per_profile: 100_000,
        }
    }
}

/// Platform keystore abstraction (iOS Keychain / Android Keystore on device).
pub trait PlatformKeyStore: Send + Sync {
    fn save_wrapped_secret(&mut self, key_id: &str, bytes: &[u8]) -> Result<(), String>;
    fn load_wrapped_secret(&self, key_id: &str) -> Result<Option<Vec<u8>>, String>;
    fn delete_secret(&mut self, key_id: &str) -> Result<(), String>;
}

/// Authenticated, integrity-checked, profile-bound laptop↔mobile transfer package (FR-54).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaptopMobilePackage {
    pub schema_version: u32,
    pub profile_id: String,
    pub payload_sha256: String,
    pub bundle: EncryptedTransferBundle,
}

pub fn create_transfer_package(
    profile_id: &str,
    passphrase: &str,
    payload: &[u8],
) -> Result<LaptopMobilePackage, MobileBridgeError> {
    let payload_sha256 = sha256_hex(payload);
    let bundle = export_encrypted_bundle(passphrase, payload)
        .map_err(|e| MobileBridgeError::Crypto(e.to_string()))?;
    Ok(LaptopMobilePackage {
        schema_version: MOBILE_SCHEMA_VERSION,
        profile_id: profile_id.to_string(),
        payload_sha256,
        bundle,
    })
}

pub fn verify_and_open_transfer_package(
    expected_profile_id: &str,
    passphrase: &str,
    pkg: &LaptopMobilePackage,
) -> Result<Vec<u8>, MobileBridgeError> {
    if pkg.schema_version != MOBILE_SCHEMA_VERSION {
        return Err(MobileBridgeError::IncompatibleSchema {
            found: pkg.schema_version,
        });
    }
    if pkg.profile_id != expected_profile_id {
        return Err(MobileBridgeError::ProfileMismatch);
    }
    let plain = import_encrypted_bundle(passphrase, &pkg.bundle)
        .map_err(|e| MobileBridgeError::Crypto(e.to_string()))?;
    if sha256_hex(&plain) != pkg.payload_sha256 {
        return Err(MobileBridgeError::IntegrityMismatch);
    }
    Ok(plain)
}

/// Guarantees mobile net-worth calculation calls the EXACT same `ps-calc` engine as desktop.
pub fn compute_mobile_net_worth(input: &KpiInput<'_>) -> Option<MoneyPaise> {
    compute_predefined_kpis(input).net_worth.amount_paise
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use ps_calc::kpi::AccountSnapshot;
    use ps_domain::{AccountType, RecordKind};

    #[test]
    fn mobile_limits_match_spec_phase2() {
        let lim = MobileLimits::default();
        assert_eq!(lim.max_storage_mb_per_profile, 150);
        assert_eq!(lim.max_files_per_batch, 20);
        assert_eq!(lim.max_txns_per_profile, 100_000);
    }

    #[test]
    fn desktop_mobile_transfer_verifies_auth_integrity_schema_and_profile() {
        let payload = br#"{"accounts":3,"net_worth_paise":35250000}"#;
        let pkg = create_transfer_package("prof-asha", "local-pass-2026", payload).unwrap();

        // Happy path
        assert_eq!(
            verify_and_open_transfer_package("prof-asha", "local-pass-2026", &pkg).unwrap(),
            payload
        );
        // Wrong passphrase
        assert!(verify_and_open_transfer_package("prof-asha", "wrong", &pkg).is_err());
        // Cross-profile import blocked
        assert!(matches!(
            verify_and_open_transfer_package("prof-other", "local-pass-2026", &pkg),
            Err(MobileBridgeError::ProfileMismatch)
        ));
        // Incompatible schema version blocked
        let mut bad_ver = pkg.clone();
        bad_ver.schema_version = 99;
        assert!(matches!(
            verify_and_open_transfer_package("prof-asha", "local-pass-2026", &bad_ver),
            Err(MobileBridgeError::IncompatibleSchema { found: 99 })
        ));
        // Tampered checksum blocked
        let mut bad_hash = pkg;
        bad_hash.payload_sha256 = "0000".into();
        assert!(matches!(
            verify_and_open_transfer_package("prof-asha", "local-pass-2026", &bad_hash),
            Err(MobileBridgeError::IntegrityMismatch)
        ));
    }

    #[test]
    fn mobile_and_desktop_net_worth_are_identical() {
        let today = NaiveDate::from_ymd_opt(2025, 5, 1).unwrap();
        let accts = vec![AccountSnapshot {
            id: "a1".into(),
            display_name: "SBI".into(),
            institution: "SBI".into(),
            last4: "1234".into(),
            account_type: AccountType::Savings,
            latest_value: MoneyPaise(12_345_678),
            invested_value: None,
            as_of_date: today,
            record_kind: RecordKind::Statement,
            source_doc: "sbi.csv".into(),
        }];
        let input = KpiInput {
            today,
            stale_days: 45,
            accounts: &accts,
            period_txns: &[],
            fds_maturing_90d_paise: MoneyPaise::ZERO,
            fd_interest_received: MoneyPaise::ZERO,
            fd_interest_expected: MoneyPaise::ZERO,
            fy_interest_income: MoneyPaise::ZERO,
            fy_tds_deducted: MoneyPaise::ZERO,
            due_30d_count: 0,
            due_30d_amount: MoneyPaise::ZERO,
            open_health_items: 0,
        };
        assert_eq!(
            compute_mobile_net_worth(&input),
            compute_predefined_kpis(&input).net_worth.amount_paise
        );
    }
}
