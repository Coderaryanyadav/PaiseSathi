//! Application service facade for Paisa Saathi.
//!
//! Coordinates session locking, keystore initialization, encrypted storage,
//! profiles, preferences, and audit/undo operations — independent of any UI framework.

pub mod ipc;

use ps_domain::{Profile, ProfileId, TextSize, UndoGroupId, ViewMode};
use ps_security::{KeystoreMetadata, RecoveryKey, SecretKey, SecurityError};
use ps_storage::{AuditEvent, EncryptedStore, StorageError};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Audit(#[from] ps_audit::AuditError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("already initialized")]
    AlreadyInitialized,
    #[error("not initialized")]
    NotInitialized,
    #[error("session is locked")]
    Locked,
}

pub struct PaisaEngine {
    data_dir: PathBuf,
    keystore_path: PathBuf,
    db_path: PathBuf,
    keystore: Option<KeystoreMetadata>,
    dek: Option<SecretKey>,
    store: Option<EncryptedStore>,
}

impl PaisaEngine {
    pub fn open_dir(data_dir: impl AsRef<Path>) -> Result<Self, EngineError> {
        let dir = data_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&dir)?;
        let keystore_path = dir.join("keystore.json");
        let db_path = dir.join("paisa_saathi.db");
        let keystore = if keystore_path.exists() {
            let raw = std::fs::read_to_string(&keystore_path)?;
            Some(serde_json::from_str(&raw)?)
        } else {
            None
        };
        Ok(Self {
            data_dir: dir,
            keystore_path,
            db_path,
            keystore,
            dek: None,
            store: None,
        })
    }

    pub fn is_initialized(&self) -> bool {
        self.keystore.is_some()
    }

    pub fn is_unlocked(&self) -> bool {
        self.store.is_some() && self.dek.is_some()
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn keystore_path(&self) -> &Path {
        &self.keystore_path
    }

    /// Re-wrap the existing DEK with a new PIN (rate-limited, atomic keystore write).
    /// Requires an unlocked session. Zero database re-encryption needed.
    pub fn rotate_pin(&mut self, current_pin: &str, new_pin: &str) -> Result<(), EngineError> {
        if !self.is_unlocked() {
            return Err(EngineError::Locked);
        }
        let meta = self.keystore.as_mut().ok_or(EngineError::NotInitialized)?;
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if now_secs < meta.locked_until_epoch_secs {
            let remaining = meta.locked_until_epoch_secs - now_secs;
            return Err(SecurityError::RateLimited(remaining).into());
        }
        match meta.rotate_pin(current_pin, new_pin) {
            Ok(()) => {
                let tmp = self.keystore_path.with_extension("json.tmp");
                std::fs::write(&tmp, serde_json::to_string_pretty(meta)?)?;
                std::fs::rename(&tmp, &self.keystore_path)?;
                Ok(())
            }
            Err(SecurityError::InvalidCredentials) => {
                meta.failed_attempts = meta.failed_attempts.saturating_add(1);
                let delay = meta.backoff_seconds();
                meta.locked_until_epoch_secs = if delay > 0 {
                    now_secs.saturating_add(delay)
                } else {
                    0
                };
                let _ = std::fs::write(&self.keystore_path, serde_json::to_string_pretty(meta)?);
                Err(SecurityError::InvalidCredentials.into())
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Reload keystore metadata from disk after an authenticated backup restore.
    pub fn reload_after_restore(&mut self) -> Result<(), EngineError> {
        self.lock();
        let raw = std::fs::read_to_string(&self.keystore_path)?;
        self.keystore = Some(serde_json::from_str(&raw)?);
        Ok(())
    }

    /// First-run secure initialization: creates Argon2id envelope keystore,
    /// opens encrypted SQLCipher DB, runs migrations, and creates default profile.
    pub fn initialize_first_run(
        &mut self,
        pin: &str,
        owner_name: &str,
        preferred_lang: &str,
    ) -> Result<(Profile, RecoveryKey), EngineError> {
        self.initialize_first_run_with_kdf(
            pin,
            owner_name,
            preferred_lang,
            ps_security::ARGON2_M_COST_KIB,
            ps_security::ARGON2_T_COST,
            ps_security::ARGON2_P_COST,
        )
    }

    /// Configurable KDF cost strictly for fast automated tests.
    pub fn initialize_first_run_with_kdf(
        &mut self,
        pin: &str,
        owner_name: &str,
        preferred_lang: &str,
        m_cost: u32,
        t_cost: u32,
        p_cost: u32,
    ) -> Result<(Profile, RecoveryKey), EngineError> {
        if self.keystore.is_some() {
            return Err(EngineError::AlreadyInitialized);
        }
        let (meta, dek, recovery) =
            KeystoreMetadata::initialize_with_params(pin, m_cost, t_cost, p_cost)?;
        let mut store = EncryptedStore::open_encrypted(&self.db_path, &dek)?;
        let (profile, _) = store.create_profile(owner_name, preferred_lang)?;
        std::fs::write(&self.keystore_path, serde_json::to_string_pretty(&meta)?)?;
        self.keystore = Some(meta);
        self.dek = Some(dek);
        self.store = Some(store);
        Ok((profile, recovery))
    }

    pub fn unlock(&mut self, pin: &str) -> Result<(), EngineError> {
        let meta = self.keystore.as_mut().ok_or(EngineError::NotInitialized)?;
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if now_secs < meta.locked_until_epoch_secs {
            let remaining = meta.locked_until_epoch_secs - now_secs;
            return Err(SecurityError::RateLimited(remaining).into());
        }
        match meta.unlock_with_pin(pin) {
            Ok(dek) => {
                meta.failed_attempts = 0;
                meta.locked_until_epoch_secs = 0;
                std::fs::write(&self.keystore_path, serde_json::to_string_pretty(meta)?)?;
                let store = EncryptedStore::open_encrypted(&self.db_path, &dek)?;
                self.dek = Some(dek);
                self.store = Some(store);
                Ok(())
            }
            Err(e) => {
                meta.failed_attempts = meta.failed_attempts.saturating_add(1);
                let delay = meta.backoff_seconds();
                meta.locked_until_epoch_secs = if delay > 0 {
                    now_secs.saturating_add(delay)
                } else {
                    0
                };
                let _ = std::fs::write(&self.keystore_path, serde_json::to_string_pretty(meta)?);
                Err(e.into())
            }
        }
    }

    /// Drop active DB handle and zeroize in-memory DEK.
    pub fn lock(&mut self) {
        self.store = None;
        self.dek = None;
    }

    pub fn list_profiles(&self) -> Result<Vec<Profile>, EngineError> {
        let store = self.store.as_ref().ok_or(EngineError::Locked)?;
        Ok(store.list_profiles()?)
    }

    pub fn update_preferences(
        &mut self,
        profile_id: &ProfileId,
        preferred_lang: &str,
        view_mode: ViewMode,
        text_size: TextSize,
    ) -> Result<(Profile, UndoGroupId), EngineError> {
        let store = self.store.as_mut().ok_or(EngineError::Locked)?;
        Ok(store.update_profile_preferences(profile_id, preferred_lang, view_mode, text_size)?)
    }

    pub fn undo_preferences(
        &mut self,
        profile_id: &ProfileId,
        undo_group: &UndoGroupId,
    ) -> Result<Profile, EngineError> {
        let store = self.store.as_mut().ok_or(EngineError::Locked)?;
        Ok(ps_audit::undo_profile_preferences(store, profile_id, undo_group)?)
    }

    pub fn list_audit_events(&self, profile_id: &ProfileId) -> Result<Vec<AuditEvent>, EngineError> {
        let store = self.store.as_ref().ok_or(EngineError::Locked)?;
        Ok(ps_audit::list_events(store, profile_id)?)
    }

    pub fn store(&self) -> Option<&EncryptedStore> {
        self.store.as_ref()
    }

    pub fn store_mut(&mut self) -> Option<&mut EncryptedStore> {
        self.store.as_mut()
    }

    /// Internal read-only borrow of the unwrapped DEK for encrypted Locker operations.
    /// Never serialized or returned across IPC.
    pub(crate) fn dek(&self) -> Option<&SecretKey> {
        self.dek.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn full_engine_lifecycle_init_lock_unlock_audit_undo() {
        let dir = tempdir().unwrap();
        let mut engine = PaisaEngine::open_dir(dir.path()).unwrap();
        assert!(!engine.is_initialized());
        assert!(engine.list_profiles().is_err());

        let (profile, _recovery) = engine
            .initialize_first_run_with_kdf("654321", "Asha", "en", 8_192, 1, 1)
            .unwrap();
        assert!(engine.is_initialized());
        assert!(engine.is_unlocked());

        let (updated, undo_group) = engine
            .update_preferences(&profile.id, "hi", ViewMode::Detailed, TextSize::ExtraLarge)
            .unwrap();
        assert_eq!(updated.preferred_lang, "hi");

        engine.lock();
        assert!(!engine.is_unlocked());
        assert!(engine.list_profiles().is_err());
        assert!(engine.unlock("111111").is_err());
        assert!(!engine.is_unlocked());

        engine.unlock("654321").unwrap();
        assert!(engine.is_unlocked());
        assert_eq!(engine.list_profiles().unwrap().len(), 1);
        assert_eq!(engine.list_audit_events(&profile.id).unwrap().len(), 2);

        let restored = engine.undo_preferences(&profile.id, &undo_group).unwrap();
        assert_eq!(restored.preferred_lang, "en");
        assert_eq!(restored.view_mode, ViewMode::Simple);
    }
}
