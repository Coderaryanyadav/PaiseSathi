//! Strongly-typed, profile-scoped, session-checked IPC command layer for Paisa Saathi.
//!
//! Every desktop Tauri command delegates straight here so that authentication,
//! session expiry, rate-limiting, input validation, profile isolation, and error
//! codes are 100% unit- and integration-testable offline without a WebView.
//!
//! Security rules enforced:
//! - No arbitrary filesystem paths (caller supplies file bytes + basename only).
//! - No raw SQL exposure.
//! - No shell execution.
//! - Every financial read/write requires an unlocked, non-expired session.

use crate::{EngineError, PaisaEngine};
use chrono::NaiveDate;
use ps_calc::calendar::{upcoming_reminders, ReminderItem, ReminderStatus, ReminderType};
use ps_calc::kpi::{compute_predefined_kpis, AccountSnapshot, KpiInput, LedgerEntry, PredefinedKpis};
use ps_calc::money_story::{build_monthly_money_story, MonthlyMoneyStory};
use ps_domain::{AccountType, MaskedLast4, MoneyPaise, Profile, ProfileId, RecordKind, TextSize, UndoGroupId, ViewMode};
use ps_extract::model::DocumentKind;
use ps_family::locker::FinancialLocker;
use ps_ingest::{FileItemStatus, IngestionBatch};
use ps_query::{answer_question, suggested_questions, QueryAnswer, QueryContext, QueryLang};
use ps_rules::engine::{CategoryRule, RuleChangePreview, RuleEngine, RuleTargetTxn};
use ps_rules::MatchingThresholds;
use ps_security::SecurityError;
use ps_storage::{
    AccountSummary, NewFdRow, NewInterestCertRow, NewMutualFundRow, NewShareRow, NewSourceTxnRow,
    StoredLockerMeta, StoredReminder, StoredTransaction,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub const DEFAULT_SESSION_TTL_SECS: u64 = 15 * 60; // 15 minutes inactivity timeout

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcError {
    pub code: &'static str,
    pub message: String,
}

impl IpcError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl From<EngineError> for IpcError {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::Locked => Self::new("SESSION_LOCKED", "Session is locked. Enter your PIN."),
            EngineError::NotInitialized => Self::new("NOT_INITIALIZED", "Create a profile and PIN first."),
            EngineError::AlreadyInitialized => Self::new("ALREADY_INITIALIZED", "Paisa Saathi is already initialized."),
            EngineError::Security(SecurityError::RateLimited(secs)) => {
                Self::new("RATE_LIMITED", format!("Too many wrong PIN attempts. Wait {secs} seconds."))
            }
            EngineError::Security(SecurityError::InvalidCredentials) => {
                Self::new("INVALID_PIN", "Incorrect PIN or recovery key.")
            }
            EngineError::Security(SecurityError::PinTooShort) => {
                Self::new("PIN_TOO_SHORT", "PIN must be at least 4 characters.")
            }
            other => Self::new("ENGINE_ERROR", other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatusDto {
    pub initialized: bool,
    pub unlocked: bool,
    pub session_expired: bool,
    pub active_profile: Option<Profile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitFirstRunRequest {
    pub pin: String,
    pub owner_name: String,
    pub preferred_lang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitFirstRunResponse {
    pub profile: Profile,
    /// Displayed ONCE during setup; user must store securely offline (ADR-008).
    pub one_time_recovery_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePrefsRequest {
    pub profile_id: String,
    pub preferred_lang: String,
    pub view_mode: ViewMode,
    pub text_size: TextSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadFilePayload {
    /// Sanitized basename only (no directory traversal allowed).
    pub filename: String,
    pub bytes: Vec<u8>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReviewDto {
    pub filename: String,
    pub sha256_hex: String,
    pub status: String,
    pub doc_kind: Option<DocumentKind>,
    pub detected_institution: Option<String>,
    pub detected_account_type: Option<AccountType>,
    pub record_count: usize,
    pub saved_txn_count: usize,
    pub saved_account_id: Option<String>,
    pub warnings: Vec<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAccountRequest {
    pub profile_id: String,
    pub institution: String,
    pub display_name: String,
    pub last4: String,
    pub account_type: AccountType,
    pub latest_value_paise: Option<i64>,
    pub record_kind: RecordKind,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnapshotResponse {
    pub kpis: PredefinedKpis,
    pub money_story: MonthlyMoneyStory,
    pub upcoming_reminders: Vec<ReminderItem>,
    pub suggested_questions: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskRequest {
    pub profile_id: String,
    pub question: String,
    pub period_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddReminderRequest {
    pub title: String,
    pub due_date: String, // YYYY-MM-DD
    pub amount_paise: Option<i64>,
    pub recurrence: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualCashEntryRequest {
    pub profile_id: String,
    pub account_id: Option<String>,
    pub txn_date: String, // YYYY-MM-DD
    pub description: String,
    /// Positive for income, negative for expense.
    pub amount_paise: i64,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveRuleRequest {
    pub id: Option<String>,
    pub priority: u32,
    pub enabled: bool,
    pub keyword: String,
    pub target_category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockerStoreRequest {
    pub profile_id: String,
    pub title: String,
    pub doc_type: String,
    pub institution: String,
    pub document_date: String,
    pub keywords: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockerItemDto {
    pub id: String,
    pub title: String,
    pub doc_type: String,
    pub institution: String,
    pub document_date: String,
    pub keywords: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FamilyProfileDto {
    pub id: String,
    pub display_name: String,
    pub preferred_lang: String,
    pub is_active_session: bool,
    pub created_at: String,
}

/// Stateful desktop IPC session wrapper holding the engine, expiry timer, rules,
/// and encrypted Locker handle. All financial data, fingerprints, and reminders
/// persist in SQLCipher (never volatile memory).
pub struct IpcService {
    pub engine: PaisaEngine,
    pub session_ttl: Duration,
    last_activity: Option<Instant>,
    pub rules: RuleEngine,
    pub locker: FinancialLocker,
    thresholds: MatchingThresholds,
}

impl IpcService {
    pub fn open(data_dir: impl AsRef<std::path::Path>) -> Result<Self, IpcError> {
        let dir = data_dir.as_ref();
        let engine = PaisaEngine::open_dir(dir)?;
        let locker = FinancialLocker::open(dir.join("locker"))
            .map_err(|e| IpcError::new("LOCKER_ERROR", e.to_string()))?;
        let thresholds = MatchingThresholds::from_json(include_str!("../../../packs/rules/built_in_defaults.json"))
            .map_err(|e| IpcError::new("RULES_ERROR", e.to_string()))?;
        Ok(Self {
            engine,
            session_ttl: Duration::from_secs(DEFAULT_SESSION_TTL_SECS),
            last_activity: None,
            rules: RuleEngine::with_builtins(),
            locker,
            thresholds,
        })
    }

    fn sync_rules_from_db(&mut self, pid: &ProfileId) {
        if let Some(store) = self.engine.store() {
            if let Ok(Some(json)) = store.load_category_rules_json(pid) {
                if let Ok(saved) = serde_json::from_str::<Vec<CategoryRule>>(&json) {
                    if !saved.is_empty() {
                        self.rules.rules = saved;
                    }
                }
            }
        }
    }

    fn persist_rules(&mut self, pid: &ProfileId) -> Result<(), IpcError> {
        let json = serde_json::to_string(&self.rules.rules)
            .map_err(|e| IpcError::new("RULES_ERROR", e.to_string()))?;
        let store = self
            .engine
            .store_mut()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .save_category_rules_json(pid, &json)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    fn active_profile_id(&self) -> Result<ProfileId, IpcError> {
        let profiles = self.engine.list_profiles()?;
        profiles
            .into_iter()
            .next()
            .map(|p| p.id)
            .ok_or_else(|| IpcError::new("NOT_INITIALIZED", "Create a profile first."))
    }

    fn require_authorized_profile(&self, requested_profile_id: &str) -> Result<ProfileId, IpcError> {
        let active = self.active_profile_id()?;
        if requested_profile_id != active.as_str() {
            return Err(IpcError::new(
                "UNAUTHORIZED_PROFILE",
                "Access denied: requested profile does not match the active unlocked session.",
            ));
        }
        Ok(active)
    }

    fn touch_and_require_unlocked(&mut self) -> Result<(), IpcError> {
        if !self.engine.is_unlocked() {
            return Err(IpcError::new("SESSION_LOCKED", "Session is locked. Enter your PIN."));
        }
        if let Some(last) = self.last_activity {
            if last.elapsed() > self.session_ttl {
                self.engine.lock();
                self.last_activity = None;
                return Err(IpcError::new("SESSION_EXPIRED", "Session expired due to inactivity. Unlock again."));
            }
        }
        self.last_activity = Some(Instant::now());
        Ok(())
    }

    fn validate_basename(name: &str) -> Result<String, IpcError> {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
            return Err(IpcError::new("INVALID_FILENAME", "Filename must be a plain basename without paths."));
        }
        Ok(trimmed.to_string())
    }

    pub fn status(&mut self) -> EngineStatusDto {
        let mut session_expired = false;
        if self.engine.is_unlocked() {
            if let Some(last) = self.last_activity {
                if last.elapsed() > self.session_ttl {
                    self.engine.lock();
                    self.last_activity = None;
                    session_expired = true;
                }
            }
        }
        let active_profile = if self.engine.is_unlocked() {
            self.engine.list_profiles().ok().and_then(|mut v| v.drain(..).next())
        } else {
            None
        };
        EngineStatusDto {
            initialized: self.engine.is_initialized(),
            unlocked: self.engine.is_unlocked(),
            session_expired,
            active_profile,
        }
    }

    pub fn init_first_run(&mut self, req: InitFirstRunRequest) -> Result<InitFirstRunResponse, IpcError> {
        if req.owner_name.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Display name cannot be empty."));
        }
        let (profile, recovery) =
            self.engine
                .initialize_first_run(&req.pin, &req.owner_name, &req.preferred_lang)?;
        self.last_activity = Some(Instant::now());
        Ok(InitFirstRunResponse {
            profile,
            one_time_recovery_key: recovery.as_str().to_string(),
        })
    }

    pub fn unlock(&mut self, pin: &str) -> Result<EngineStatusDto, IpcError> {
        self.engine.unlock(pin)?;
        self.apply_persisted_auto_lock();
        self.last_activity = Some(Instant::now());
        Ok(self.status())
    }

    fn apply_persisted_auto_lock(&mut self) {
        if let Some(store) = self.engine.store() {
            if let Ok(Some(val)) = store.get_vault_setting("auto_lock_minutes") {
                self.session_ttl = auto_lock_duration(&val);
            }
        }
    }

    pub fn change_pin(&mut self, current_pin: &str, new_pin: &str) -> Result<(), IpcError> {
        self.touch_and_require_unlocked()?;
        self.engine.rotate_pin(current_pin, new_pin)?;
        Ok(())
    }

    pub fn get_auto_lock(&mut self) -> Result<String, IpcError> {
        self.touch_and_require_unlocked()?;
        let store = self
            .engine
            .store()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let val = store
            .get_vault_setting("auto_lock_minutes")
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?
            .unwrap_or_else(|| "15".to_string());
        Ok(val)
    }

    pub fn set_auto_lock(&mut self, minutes: &str) -> Result<String, IpcError> {
        self.touch_and_require_unlocked()?;
        let normalized = match minutes.trim() {
            "5" | "15" | "30" | "never" => minutes.trim().to_string(),
            _ => return Err(IpcError::new("INVALID_INPUT", "Auto-lock must be 5, 15, 30, or never.")),
        };
        let store = self
            .engine
            .store_mut()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .set_vault_setting("auto_lock_minutes", &normalized)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        self.session_ttl = auto_lock_duration(&normalized);
        Ok(normalized)
    }

    /// Export a self-contained encrypted backup bundle (SQLCipher DB + wrapped keystore + SHA-256).
    /// Zero plaintext financial records or raw DEKs ever leave disk.
    pub fn export_encrypted_backup(&mut self) -> Result<Vec<u8>, IpcError> {
        self.touch_and_require_unlocked()?;
        let db_bytes = std::fs::read(self.engine.db_path())
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        let ks_bytes = std::fs::read(self.engine.keystore_path())
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        let mut hasher = Sha256::new();
        hasher.update(&db_bytes);
        hasher.update(b"::");
        hasher.update(&ks_bytes);
        let sha256_hex = hex::encode(hasher.finalize());
        let now_rfc3339 = chrono::Utc::now().to_rfc3339();
        let bundle = EncryptedBackupEnvelope {
            format: "paisa-saathi-backup-v1".to_string(),
            created_at: now_rfc3339.clone(),
            sha256_hex,
            db_hex: hex::encode(&db_bytes),
            keystore_hex: hex::encode(&ks_bytes),
        };
        if let Some(store) = self.engine.store() {
            let _ = store.set_vault_setting("last_backup_at", &now_rfc3339);
        }
        serde_json::to_vec(&bundle).map_err(|e| IpcError::new("BACKUP_ERROR", e.to_string()))
    }

    pub fn get_last_backup_at(&mut self) -> Result<Option<String>, IpcError> {
        self.touch_and_require_unlocked()?;
        let store = self
            .engine
            .store()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .get_vault_setting("last_backup_at")
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    pub fn update_transaction_category(
        &mut self,
        profile_id: &str,
        txn_id: &str,
        category: &str,
    ) -> Result<(), IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let clean = category.trim().to_lowercase();
        if clean.is_empty() || clean.len() > 40 {
            return Err(IpcError::new("INVALID_INPUT", "Category must be 1 to 40 characters."));
        }
        let store = self
            .engine
            .store()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let ok = store
            .update_transaction_category(&pid, txn_id, &clean)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        if !ok {
            return Err(IpcError::new("NOT_FOUND", "Transaction not found for this profile."));
        }
        Ok(())
    }

    pub fn apply_rules_existing(&mut self, profile_id: &str) -> Result<usize, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        self.sync_rules_from_db(&pid);
        let mut active: Vec<(u32, String, String)> = self
            .rules
            .rules
            .iter()
            .filter(|r| r.enabled)
            .map(|r| (r.priority, r.keyword.trim().to_lowercase(), r.target_category.trim().to_lowercase()))
            .collect();
        active.sort_by_key(|(p, _, _)| *p);
        let pairs: Vec<(String, String)> = active.into_iter().map(|(_, k, c)| (k, c)).collect();
        let store = self
            .engine
            .store_mut()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .apply_category_rules_bulk(&pid, &pairs)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    /// Validate integrity checksum and atomically restore an encrypted backup bundle.
    /// Locks the current session so the user unlocks with the restored backup's PIN.
    pub fn restore_encrypted_backup(&mut self, bytes: &[u8]) -> Result<(), IpcError> {
        if bytes.is_empty() || bytes.len() > 250 * 1024 * 1024 {
            return Err(IpcError::new("INVALID_BACKUP", "Backup file is empty or exceeds size limit."));
        }
        let bundle: EncryptedBackupEnvelope = serde_json::from_slice(bytes)
            .map_err(|_| IpcError::new("INVALID_BACKUP", "Not a valid Paisa Saathi backup file."))?;
        if bundle.format != "paisa-saathi-backup-v1" {
            return Err(IpcError::new("INVALID_BACKUP", "Unsupported backup format version."));
        }
        let db_bytes = hex::decode(&bundle.db_hex)
            .map_err(|_| IpcError::new("INVALID_BACKUP", "Corrupted database payload in backup."))?;
        let ks_bytes = hex::decode(&bundle.keystore_hex)
            .map_err(|_| IpcError::new("INVALID_BACKUP", "Corrupted keystore payload in backup."))?;
        let mut hasher = Sha256::new();
        hasher.update(&db_bytes);
        hasher.update(b"::");
        hasher.update(&ks_bytes);
        let actual_hex = hex::encode(hasher.finalize());
        if actual_hex != bundle.sha256_hex {
            return Err(IpcError::new("INVALID_BACKUP", "Backup integrity checksum mismatch — restore aborted."));
        }
        // Validate keystore JSON parses cleanly before touching disk
        let _: ps_security::KeystoreMetadata = serde_json::from_slice(&ks_bytes)
            .map_err(|_| IpcError::new("INVALID_BACKUP", "Backup keystore metadata is malformed."))?;

        self.lock();
        let db_tmp = self.engine.db_path().with_extension("db.restore.tmp");
        let ks_tmp = self.engine.keystore_path().with_extension("json.restore.tmp");
        std::fs::write(&db_tmp, &db_bytes)
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        std::fs::write(&ks_tmp, &ks_bytes)
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        std::fs::rename(&db_tmp, self.engine.db_path())
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        std::fs::rename(&ks_tmp, self.engine.keystore_path())
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;
        self.engine.reload_after_restore()?;
        Ok(())
    }

    /// Speak text offline via macOS built-in `/usr/bin/say` (argument array, zero shell).
    pub fn tts_speak(&mut self, text: &str, lang: &str) -> Result<(), IpcError> {
        self.touch_and_require_unlocked()?;
        let clean = text.trim();
        if clean.is_empty() {
            return Ok(());
        }
        let clipped: String = clean.chars().take(600).collect();
        #[cfg(target_os = "macos")]
        {
            let voice = match lang {
                "hi" => "Lekha",
                _ => "Samantha",
            };
            let _ = std::process::Command::new("/usr/bin/say")
                .args(["-v", voice, "--", &clipped])
                .spawn()
                .or_else(|_| std::process::Command::new("/usr/bin/say").args(["--", &clipped]).spawn())
                .map_err(|e| IpcError::new("TTS_UNAVAILABLE", format!("Offline speech unavailable: {e}")))?;
            Ok(())
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (clipped, lang);
            Err(IpcError::new("TTS_UNAVAILABLE", "Offline system TTS is currently supported on macOS."))
        }
    }

    /// Run offline Tesseract OCR on an uploaded image (PNG/JPG/TIFF) via a secure temp file.
    pub fn ocr_scan_bytes(&mut self, filename: &str, bytes: &[u8]) -> Result<String, IpcError> {
        self.touch_and_require_unlocked()?;
        let base = Self::validate_basename(filename)?;
        if bytes.is_empty() || bytes.len() > 25 * 1024 * 1024 {
            return Err(IpcError::new("INVALID_FILE", "Image file is empty or exceeds 25 MB limit."));
        }
        let ext = base
            .rsplit('.')
            .next()
            .unwrap_or("png")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "tif" | "tiff" | "bmp") {
            return Err(IpcError::new("INVALID_FILE", "OCR supports PNG, JPG, TIFF, or BMP images."));
        }
        let tmp_path = std::env::temp_dir().join(format!("ps_ocr_{}.{ext}", uuid::Uuid::now_v7()));
        std::fs::write(&tmp_path, bytes)
            .map_err(|e| IpcError::new("IO_ERROR", e.to_string()))?;

        let tesseract_bin = if std::path::Path::new("/opt/homebrew/bin/tesseract").exists() {
            "/opt/homebrew/bin/tesseract"
        } else {
            "tesseract"
        };
        let out = std::process::Command::new(tesseract_bin)
            .arg(&tmp_path)
            .arg("stdout")
            .args(["-l", "eng", "--psm", "6"])
            .output();
        let _ = std::fs::remove_file(&tmp_path);

        match out {
            Ok(res) if res.status.success() => {
                Ok(String::from_utf8_lossy(&res.stdout).trim().to_string())
            }
            Ok(res) => Err(IpcError::new(
                "OCR_ERROR",
                format!("Tesseract OCR failed: {}", String::from_utf8_lossy(&res.stderr).trim()),
            )),
            Err(e) => Err(IpcError::new(
                "OCR_UNAVAILABLE",
                format!("Offline Tesseract OCR binary not found on this machine: {e}"),
            )),
        }
    }

    pub fn lock(&mut self) {
        self.engine.lock();
        self.last_activity = None;
    }

    pub fn list_profiles(&mut self) -> Result<Vec<Profile>, IpcError> {
        self.touch_and_require_unlocked()?;
        Ok(self.engine.list_profiles()?)
    }

    pub fn update_preferences(&mut self, req: UpdatePrefsRequest) -> Result<(Profile, String), IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(&req.profile_id)?;
        let (p, ug) = self
            .engine
            .update_preferences(&pid, &req.preferred_lang, req.view_mode, req.text_size)?;
        Ok((p, ug.as_str().to_string()))
    }

    pub fn undo_preferences(&mut self, profile_id: &str, undo_group_id: &str) -> Result<Profile, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        Ok(self.engine.undo_preferences(
            &pid,
            &UndoGroupId::from_string(undo_group_id),
        )?)
    }

    pub fn create_account(&mut self, req: CreateAccountRequest) -> Result<String, IpcError> {
        self.touch_and_require_unlocked()?;
        if req.institution.trim().is_empty() || req.display_name.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Institution and account name are required."));
        }
        let last4 = MaskedLast4::new(&req.last4)
            .map_err(|e| IpcError::new("INVALID_LAST4", e.to_string()))?;
        let pid = self.require_authorized_profile(&req.profile_id)?;
        let store = self.engine.store_mut().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let id = store
            .create_account(
                &pid,
                req.institution.trim(),
                req.display_name.trim(),
                &last4,
                req.account_type,
                req.latest_value_paise.map(MoneyPaise),
                req.record_kind,
            )
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(id.as_str().to_string())
    }

    pub fn list_accounts(&mut self, profile_id: &str) -> Result<Vec<AccountSummary>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let store = self.engine.store().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .list_accounts(&pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    pub fn list_transactions(&mut self, profile_id: &str) -> Result<Vec<StoredTransaction>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let store = self.engine.store().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .list_transactions(&pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    /// Ingest, extract, and atomically persist uploaded files into SQLCipher with
    /// persistent duplicate detection, error isolation, and immutable source_rows.
    pub fn ingest_files(&mut self, files: Vec<UploadFilePayload>) -> Result<Vec<FileReviewDto>, IpcError> {
        self.touch_and_require_unlocked()?;
        let active_pid = self.active_profile_id()?;
        let mut sanitized = Vec::with_capacity(files.len());
        let mut passwords = Vec::with_capacity(files.len());
        for f in files {
            let name = Self::validate_basename(&f.filename)?;
            passwords.push(f.password);
            sanitized.push((name, f.bytes));
        }

        // Load persisted SHA-256 fingerprints straight from SQLCipher.
        let persisted_fps: HashSet<String> = self
            .engine
            .store()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?
            .list_document_fingerprints(&active_pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?
            .into_iter()
            .collect();

        let mut batch = IngestionBatch::new(sanitized, persisted_fps, self.thresholds.clone())
            .map_err(|e| IpcError::new("BATCH_LIMIT", e.to_string()))?;
        for (i, pw) in passwords.into_iter().enumerate() {
            if let Some(p) = pw {
                batch.supply_password(i, p);
            }
        }
        batch.process_all();

        let mut out = Vec::with_capacity(batch.items.len());
        for item in batch.items {
            match &item.status {
                FileItemStatus::NeedsReview => {
                    let mut saved_txn_count = 0usize;
                    let mut saved_account_id: Option<String> = None;
                    let mut warnings = item
                        .extracted
                        .as_ref()
                        .map(|x| x.warnings.clone())
                        .unwrap_or_default();
                    let doc_kind = item.extracted.as_ref().map(|x| x.doc_kind);
                    let inst = item
                        .extracted
                        .as_ref()
                        .and_then(|x| x.detected_institution.clone());
                    let acct_type = item.extracted.as_ref().map(|x| x.detected_account_type);
                    let count = item.extracted.as_ref().map(|x| x.record_count()).unwrap_or(0);

                    if let Some(doc) = item.extracted.as_ref() {
                        let inst_name = doc
                            .detected_institution
                            .clone()
                            .unwrap_or_else(|| "Unknown Institution".into());
                        let acct_name = doc
                            .detected_account_name
                            .clone()
                            .unwrap_or_else(|| format!("{inst_name} {}", doc.detected_account_type.as_db_str()));

                        let store = self
                            .engine
                            .store_mut()
                            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;

                        // Derive masked last4 digits from filename/account name when present (prevents merging two accounts at same bank).
                        let detected_last4_str = extract_last4_hint(doc.detected_account_name.as_deref())
                            .or_else(|| extract_last4_hint(Some(&item.filename)))
                            .unwrap_or_else(|| "0000".into());

                        // Reuse matching account (institution + type + last4) or create a separate one.
                        let existing_accts = store
                            .list_accounts(&active_pid)
                            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
                        let acct_id = if let Some(found) = existing_accts.iter().find(|a| {
                            a.institution.eq_ignore_ascii_case(&inst_name)
                                && a.account_type == doc.detected_account_type.as_db_str()
                                && a.last4 == detected_last4_str
                        }) {
                            found.id.clone()
                        } else {
                            let last4 = MaskedLast4::new(&detected_last4_str)
                                .map_err(|e| IpcError::new("INVALID_LAST4", e.to_string()))?;
                            store
                                .create_account(
                                    &active_pid,
                                    &inst_name,
                                    &acct_name,
                                    &last4,
                                    doc.detected_account_type,
                                    doc.closing_balance_paise,
                                    RecordKind::Statement,
                                )
                                .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?
                        };

                        // Occurrence-aware row fingerprints (preserves genuine identical repeats!).
                        let mut occ_counts: HashMap<String, i64> = HashMap::new();
                        let mut rows: Vec<NewSourceTxnRow> = Vec::with_capacity(doc.bank_transactions.len());
                        for t in &doc.bank_transactions {
                            let Some(date) = t.txn_date else { continue };
                            let Some(amount) = t.amount_paise else { continue };
                            let date_str = date.format("%Y-%m-%d").to_string();
                            let base_sig = format!(
                                "{}|{}|{}|{}",
                                date_str,
                                amount.as_paise(),
                                t.description.trim().to_lowercase(),
                                t.reference_no.as_deref().unwrap_or("")
                            );
                            let fp = hex::encode(Sha256::digest(base_sig.as_bytes()));
                            let ord = occ_counts.entry(fp.clone()).or_insert(0);
                            *ord += 1;
                            let raw_json = serde_json::json!({
                                "original_text": t.provenance.original_text,
                                "page_num": t.provenance.page_num,
                                "row_num": t.provenance.row_num,
                            })
                            .to_string();
                            rows.push(NewSourceTxnRow {
                                page_num: t.provenance.page_num as i64,
                                row_num: t.provenance.row_num as i64,
                                raw_json,
                                txn_date: date_str,
                                description: t.description.clone(),
                                amount_paise: amount,
                                running_balance_paise: t.running_balance_paise,
                                reference_no: t.reference_no.clone(),
                                category: None,
                                row_fingerprint: fp,
                                occurrence_ordinal: *ord,
                            });
                        }

                        let doc_kind_str = serde_json::to_value(doc.doc_kind)
                            .ok()
                            .and_then(|v| v.as_str().map(|s| s.to_string()))
                            .unwrap_or_else(|| "unknown".into());
                        let last_date = doc.period_end.map(|d| d.format("%Y-%m-%d").to_string());
                        let (_doc_id, saved) = store
                            .persist_document_bundle(
                                &active_pid,
                                &acct_id,
                                &item.filename,
                                &doc_kind_str,
                                doc.detected_institution.as_deref(),
                                &item.sha256_hex,
                                doc.byte_size as i64,
                                doc.closing_balance_paise,
                                last_date.as_deref(),
                                &rows,
                            )
                            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
                        let fd_rows: Vec<NewFdRow> = doc
                            .fd_records
                            .iter()
                            .map(|f| NewFdRow {
                                fd_number: f.fd_number.clone(),
                                institution: f.institution.clone(),
                                principal_paise: f.principal_paise,
                                interest_rate_bps: f.interest_rate_bps,
                                start_date: f.start_date.map(|d| d.format("%Y-%m-%d").to_string()),
                                maturity_date: f.maturity_date.map(|d| d.format("%Y-%m-%d").to_string()),
                                maturity_amount_paise: f.maturity_amount_paise,
                                interest_payout: f.interest_payout.clone(),
                            })
                            .collect();
                        let ic_rows: Vec<NewInterestCertRow> = doc
                            .interest_certificates
                            .iter()
                            .map(|c| NewInterestCertRow {
                                institution: c.institution.clone(),
                                financial_year: c.financial_year.clone(),
                                interest_paise: c.interest_paise,
                                tds_paise: c.tds_paise,
                            })
                            .collect();
                        let mf_rows: Vec<NewMutualFundRow> = doc
                            .mutual_fund_entries
                            .iter()
                            .map(|m| NewMutualFundRow {
                                scheme_name: m.scheme_name.clone(),
                                rta: m.rta.clone(),
                                entry_kind: m.entry_kind.clone(),
                                txn_date: m.txn_date.map(|d| d.format("%Y-%m-%d").to_string()),
                                units_dec: m.units.map(|d| d.to_string()),
                                nav_dec: m.nav.map(|d| d.to_string()),
                                cost_paise: m.cost_paise,
                                market_value_paise: m.market_value_paise,
                            })
                            .collect();
                        let sh_rows: Vec<NewShareRow> = doc
                            .share_entries
                            .iter()
                            .map(|s| NewShareRow {
                                symbol: s.symbol.clone(),
                                entry_kind: s.entry_kind.clone(),
                                trade_date: s.trade_date.map(|d| d.format("%Y-%m-%d").to_string()),
                                quantity_dec: s.quantity.map(|d| d.to_string()),
                                price_dec: s.price.map(|d| d.to_string()),
                                cost_paise: s.cost_paise,
                                current_value_paise: s.current_value_paise,
                                reference_no: s.reference_no.clone(),
                            })
                            .collect();
                        let structured_saved = if !fd_rows.is_empty()
                            || !ic_rows.is_empty()
                            || !mf_rows.is_empty()
                            || !sh_rows.is_empty()
                        {
                            store
                                .persist_structured_records(
                                    &active_pid,
                                    &_doc_id,
                                    &fd_rows,
                                    &ic_rows,
                                    &mf_rows,
                                    &sh_rows,
                                )
                                .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?
                        } else {
                            0
                        };
                        saved_txn_count = saved + structured_saved;
                        saved_account_id = Some(acct_id.as_str().to_string());
                        if saved_txn_count == 0 && count > 0 {
                            warnings.push("Document metadata stored; transaction rows were already recorded.".into());
                        }
                    }

                    out.push(FileReviewDto {
                        filename: item.filename,
                        sha256_hex: item.sha256_hex,
                        status: "imported".into(),
                        doc_kind,
                        detected_institution: inst,
                        detected_account_type: acct_type,
                        record_count: count,
                        saved_txn_count,
                        saved_account_id,
                        warnings,
                        error_message: None,
                    });
                }
                FileItemStatus::NeedsPassword => out.push(FileReviewDto {
                    filename: item.filename,
                    sha256_hex: item.sha256_hex,
                    status: "needs_password".into(),
                    doc_kind: None,
                    detected_institution: None,
                    detected_account_type: None,
                    record_count: 0,
                    saved_txn_count: 0,
                    saved_account_id: None,
                    warnings: vec![],
                    error_message: Some("Password required".into()),
                }),
                FileItemStatus::Duplicate { .. } => out.push(FileReviewDto {
                    filename: item.filename,
                    sha256_hex: item.sha256_hex,
                    status: "duplicate".into(),
                    doc_kind: None,
                    detected_institution: None,
                    detected_account_type: None,
                    record_count: 0,
                    saved_txn_count: 0,
                    saved_account_id: None,
                    warnings: vec!["Already uploaded earlier (matching SHA-256 in SQLCipher).".into()],
                    error_message: None,
                }),
                FileItemStatus::Error { message } => out.push(FileReviewDto {
                    filename: item.filename,
                    sha256_hex: item.sha256_hex,
                    status: "error".into(),
                    doc_kind: None,
                    detected_institution: None,
                    detected_account_type: None,
                    record_count: 0,
                    saved_txn_count: 0,
                    saved_account_id: None,
                    warnings: vec![],
                    error_message: Some(message.clone()),
                }),
                _ => out.push(FileReviewDto {
                    filename: item.filename,
                    sha256_hex: item.sha256_hex,
                    status: "queued".into(),
                    doc_kind: None,
                    detected_institution: None,
                    detected_account_type: None,
                    record_count: 0,
                    saved_txn_count: 0,
                    saved_account_id: None,
                    warnings: vec![],
                    error_message: None,
                }),
            }
        }
        Ok(out)
    }

    pub fn add_reminder(&mut self, req: AddReminderRequest) -> Result<ReminderItem, IpcError> {
        self.touch_and_require_unlocked()?;
        if req.title.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Reminder title is required."));
        }
        let due_date_str = req.due_date.trim().to_string();
        NaiveDate::parse_from_str(&due_date_str, "%Y-%m-%d")
            .map_err(|_| IpcError::new("INVALID_DATE", "Date must be YYYY-MM-DD."))?;
        let pid = self.active_profile_id()?;
        let store = self.engine.store_mut().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let saved = store
            .create_reminder(
                &pid,
                "other_income",
                req.title.trim(),
                &due_date_str,
                req.amount_paise.map(MoneyPaise),
                req.recurrence.as_deref(),
                "entered by you",
            )
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(map_stored_reminder(&saved))
    }

    pub fn list_reminders(&mut self, profile_id: &str) -> Result<Vec<ReminderItem>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let store = self.engine.store().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let rows = store
            .list_reminders(&pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(rows.iter().map(map_stored_reminder).collect())
    }

    pub fn toggle_reminder_done(&mut self, reminder_id: &str) -> Result<ReminderItem, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.active_profile_id()?;
        let store = self.engine.store_mut().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let saved = store
            .toggle_reminder_done(&pid, reminder_id)
            .map_err(|e| IpcError::new("NOT_FOUND", e.to_string()))?;
        Ok(map_stored_reminder(&saved))
    }

    pub fn get_snapshot(&mut self, profile_id: &str, lang: &str, period_label: &str) -> Result<SnapshotResponse, IpcError> {
        self.touch_and_require_unlocked()?;
        let accounts_raw = self.list_accounts(profile_id)?;
        let txns_raw = self.list_transactions(profile_id)?;
        let reminders = self.list_reminders(profile_id)?;
        let today = chrono::Utc::now().date_naive();
        let snapshots = map_account_summaries(&accounts_raw, today);
        let period_txns = map_period_txns(&txns_raw, today);
        let due_list = upcoming_reminders(&reminders, today, 30);
        let due_sum: i64 = due_list.iter().filter_map(|r| r.amount_paise.map(|m| m.as_paise())).sum();

        let end_90d = (today + chrono::Duration::days(90)).format("%Y-%m-%d").to_string();
        let today_str = today.format("%Y-%m-%d").to_string();
        let fds_maturing_90d_paise = self
            .engine
            .store()
            .and_then(|s| s.sum_fds_maturing_within(&ProfileId::from_string(profile_id), &today_str, &end_90d).ok())
            .unwrap_or(MoneyPaise::ZERO);
        let kpis = compute_predefined_kpis(&KpiInput {
            today,
            stale_days: self.thresholds.stale_statement_days as i64,
            accounts: &snapshots,
            period_txns: &period_txns,
            fds_maturing_90d_paise,
            fd_interest_received: MoneyPaise::ZERO,
            fd_interest_expected: MoneyPaise::ZERO,
            fy_interest_income: MoneyPaise::ZERO,
            fy_tds_deducted: MoneyPaise::ZERO,
            due_30d_count: due_list.len(),
            due_30d_amount: MoneyPaise(due_sum),
            open_health_items: 0,
        });
        let story = build_monthly_money_story(period_label, &kpis, None, MoneyPaise::ZERO);
        let qlang = if lang == "hi" { QueryLang::Hi } else { QueryLang::En };

        Ok(SnapshotResponse {
            kpis,
            money_story: story,
            upcoming_reminders: due_list.into_iter().take(3).collect(),
            suggested_questions: suggested_questions(qlang),
        })
    }

    /// Export a verified offline PDF 1.4 summary report for the active profile (FR-23, FR-75).
    pub fn export_summary_pdf(&mut self, profile_id: &str, lang: &str, period_label: &str) -> Result<Vec<u8>, IpcError> {
        let pid = self.require_authorized_profile(profile_id)?;
        let snap = self.get_snapshot(profile_id, lang, period_label)?;
        let owner = self
            .engine
            .list_profiles()?
            .into_iter()
            .find(|p| p.id == pid)
            .map(|p| p.display_name)
            .unwrap_or_else(|| "Profile".into());
        let as_of = chrono::Utc::now().date_naive().format("%Y-%m-%d").to_string();
        Ok(ps_calc::pdf_report::export_summary_pdf(
            &owner,
            period_label,
            &as_of,
            &snap.kpis,
            &snap.money_story,
        ))
    }

    pub fn ask_question(&mut self, req: AskRequest) -> Result<QueryAnswer, IpcError> {
        self.touch_and_require_unlocked()?;
        let accounts_raw = self.list_accounts(&req.profile_id)?;
        let txns_raw = self.list_transactions(&req.profile_id)?;
        let reminders = self.list_reminders(&req.profile_id)?;
        let today = chrono::Utc::now().date_naive();
        let snapshots = map_account_summaries(&accounts_raw, today);
        let period_txns = map_period_txns(&txns_raw, today);
        let due_list = upcoming_reminders(&reminders, today, 30);
        let due_sum: i64 = due_list.iter().filter_map(|r| r.amount_paise.map(|m| m.as_paise())).sum();
        let end_90d = (today + chrono::Duration::days(90)).format("%Y-%m-%d").to_string();
        let today_str = today.format("%Y-%m-%d").to_string();
        let fds_maturing_90d_paise = self
            .engine
            .store()
            .and_then(|s| s.sum_fds_maturing_within(&ProfileId::from_string(&req.profile_id), &today_str, &end_90d).ok())
            .unwrap_or(MoneyPaise::ZERO);
        let kpis = compute_predefined_kpis(&KpiInput {
            today,
            stale_days: self.thresholds.stale_statement_days as i64,
            accounts: &snapshots,
            period_txns: &period_txns,
            fds_maturing_90d_paise,
            fd_interest_received: MoneyPaise::ZERO,
            fd_interest_expected: MoneyPaise::ZERO,
            fy_interest_income: MoneyPaise::ZERO,
            fy_tds_deducted: MoneyPaise::ZERO,
            due_30d_count: due_list.len(),
            due_30d_amount: MoneyPaise(due_sum),
            open_health_items: 0,
        });
        let ctx = QueryContext {
            today,
            kpis: &kpis,
            accounts: &snapshots,
            reminders: &reminders,
            period_label: &req.period_label,
        };
        Ok(answer_question(&req.question, &ctx))
    }

    pub fn list_rules(&mut self) -> Result<Vec<CategoryRule>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.active_profile_id()?;
        self.sync_rules_from_db(&pid);
        Ok(self.rules.rules.clone())
    }

    pub fn save_rule(&mut self, req: SaveRuleRequest) -> Result<Vec<CategoryRule>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.active_profile_id()?;
        self.sync_rules_from_db(&pid);
        if req.keyword.trim().is_empty() || req.target_category.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Keyword and category are required."));
        }
        let id = req
            .id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("r_{}", uuid::Uuid::now_v7()));
        self.rules.add_or_update(CategoryRule {
            id,
            priority: req.priority,
            enabled: req.enabled,
            keyword: req.keyword.trim().to_string(),
            account_filter: None,
            min_abs_paise: None,
            max_abs_paise: None,
            target_category: req.target_category.trim().to_lowercase(),
            is_builtin: false,
        });
        self.persist_rules(&pid)?;
        Ok(self.rules.rules.clone())
    }

    pub fn undo_rules(&mut self) -> Result<Vec<CategoryRule>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.active_profile_id()?;
        self.rules.undo();
        self.persist_rules(&pid)?;
        Ok(self.rules.rules.clone())
    }

    pub fn restore_builtin_rules(&mut self) -> Result<Vec<CategoryRule>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.active_profile_id()?;
        self.rules.restore_builtins();
        self.persist_rules(&pid)?;
        Ok(self.rules.rules.clone())
    }

    pub fn preview_rule(&mut self, txns: Vec<RuleTargetTxn>) -> Result<Vec<RuleChangePreview>, IpcError> {
        self.touch_and_require_unlocked()?;
        Ok(self.rules.preview_changes(&txns))
    }

    /// Record a manual cash income/expense tagged strictly as `entered_by_you`.
    pub fn record_manual_cash_entry(&mut self, req: ManualCashEntryRequest) -> Result<StoredTransaction, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(&req.profile_id)?;
        if req.description.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Description is required."));
        }
        if req.amount_paise == 0 {
            return Err(IpcError::new("INVALID_INPUT", "Amount must be non-zero."));
        }
        let date_str = req.txn_date.trim().to_string();
        NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .map_err(|_| IpcError::new("INVALID_DATE", "Date must be YYYY-MM-DD."))?;
        let cat = if req.category.trim().is_empty() {
            "other".to_string()
        } else {
            req.category.trim().to_lowercase()
        };

        let store = self.engine.store_mut().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let existing = store
            .list_accounts(&pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        let acct_id = if let Some(explicit_id) = req.account_id.filter(|s| !s.trim().is_empty()) {
            // Verify caller-supplied account_id strictly belongs to the authorized profile.
            existing
                .iter()
                .find(|a| a.id.as_str() == explicit_id)
                .map(|a| a.id.clone())
                .ok_or_else(|| {
                    IpcError::new(
                        "UNAUTHORIZED_ACCOUNT",
                        "Account not found or does not belong to the active profile.",
                    )
                })?
        } else {
            // Reuse or auto-create a Cash Wallet account scoped to this profile.
            if let Some(cash) = existing.iter().find(|a| a.display_name.eq_ignore_ascii_case("Cash Wallet")) {
                cash.id.clone()
            } else {
                let last4 = MaskedLast4::new("0000")
                    .map_err(|e| IpcError::new("INVALID_LAST4", e.to_string()))?;
                store
                    .create_account(
                        &pid,
                        "Cash",
                        "Cash Wallet",
                        &last4,
                        AccountType::Other,
                        Some(MoneyPaise::ZERO),
                        RecordKind::EnteredByYou,
                    )
                    .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?
            }
        };

        store
            .record_manual_cash_entry(
                &pid,
                &acct_id,
                &date_str,
                req.description.trim(),
                MoneyPaise(req.amount_paise),
                &cat,
            )
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))
    }

    pub fn list_locker_items(&mut self, profile_id: &str, query: &str) -> Result<Vec<LockerItemDto>, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let q = query.trim().to_lowercase();
        let store = self
            .engine
            .store()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let metas = store
            .list_locker_meta(&pid)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(metas
            .into_iter()
            .filter(|i| {
                q.is_empty()
                    || i.title.to_lowercase().contains(&q)
                    || i.institution.to_lowercase().contains(&q)
                    || i.doc_type.to_lowercase().contains(&q)
                    || i.document_date.to_lowercase().contains(&q)
                    || i.keywords.to_lowercase().contains(&q)
            })
            .map(|i| LockerItemDto {
                id: i.id,
                title: i.title,
                doc_type: i.doc_type,
                institution: i.institution,
                document_date: i.document_date,
                keywords: i.keywords,
            })
            .collect())
    }

    pub fn store_locker_item(&mut self, req: LockerStoreRequest) -> Result<LockerItemDto, IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(&req.profile_id)?;
        if req.title.trim().is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Document title is required."));
        }
        if req.bytes.is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Choose a file to store in the Locker."));
        }
        let dek = self
            .engine
            .dek()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let item = self
            .locker
            .store_document(
                dek,
                &pid,
                req.title.trim(),
                req.doc_type.trim(),
                req.institution.trim(),
                None,
                req.document_date.trim(),
                req.keywords.trim(),
                &req.bytes,
            )
            .map_err(|e| IpcError::new("LOCKER_ERROR", e.to_string()))?;
        let meta = StoredLockerMeta {
            id: item.id.clone(),
            profile_id: pid.as_str().to_string(),
            title: item.title.clone(),
            doc_type: item.doc_type.clone(),
            institution: item.institution.clone(),
            linked_account_id: item.linked_account_id.clone(),
            document_date: item.document_date.clone(),
            keywords: item.keywords.clone(),
            blob_filename: item.blob_filename.clone(),
            nonce: item.nonce.clone(),
        };
        let store = self
            .engine
            .store_mut()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        store
            .save_locker_meta(&meta)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(LockerItemDto {
            id: item.id,
            title: item.title,
            doc_type: item.doc_type,
            institution: item.institution,
            document_date: item.document_date,
            keywords: item.keywords,
        })
    }

    pub fn delete_locker_item(&mut self, profile_id: &str, doc_id: &str) -> Result<(), IpcError> {
        self.touch_and_require_unlocked()?;
        let pid = self.require_authorized_profile(profile_id)?;
        let store = self
            .engine
            .store_mut()
            .ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let blob_opt = store
            .delete_locker_meta(&pid, doc_id)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        let blob_filename = blob_opt.ok_or_else(|| IpcError::new("NOT_FOUND", "Locker document not found."))?;
        self.locker
            .secure_delete_blob(&blob_filename)
            .map_err(|e| IpcError::new("LOCKER_ERROR", e.to_string()))?;
        self.locker.items.retain(|i| i.id != doc_id);
        Ok(())
    }

    pub fn search_locker(&mut self, profile_id: &str, query: &str) -> Result<Vec<String>, IpcError> {
        Ok(self
            .list_locker_items(profile_id, query)?
            .into_iter()
            .map(|i| i.title)
            .collect())
    }

    /// List household profiles stored in SQLCipher (max 6 per installation, FR-45).
    pub fn list_family_profiles(&mut self) -> Result<Vec<FamilyProfileDto>, IpcError> {
        self.touch_and_require_unlocked()?;
        let active = self.active_profile_id()?;
        let profiles = self.engine.list_profiles()?;
        Ok(profiles
            .into_iter()
            .map(|p| FamilyProfileDto {
                is_active_session: p.id == active,
                id: p.id.as_str().to_string(),
                display_name: p.display_name,
                preferred_lang: p.preferred_lang,
                created_at: p.created_at,
            })
            .collect())
    }

    /// Add a new independent family profile in SQLCipher (enforces max 6 limit).
    pub fn add_family_profile(&mut self, display_name: &str, preferred_lang: &str) -> Result<FamilyProfileDto, IpcError> {
        self.touch_and_require_unlocked()?;
        let trimmed = display_name.trim();
        if trimmed.is_empty() {
            return Err(IpcError::new("INVALID_INPUT", "Member name is required."));
        }
        let existing = self.engine.list_profiles()?;
        if existing.len() >= 6 {
            return Err(IpcError::new("PROFILE_LIMIT", "Maximum of 6 profiles per installation reached."));
        }
        let store = self.engine.store_mut().ok_or_else(|| IpcError::new("SESSION_LOCKED", "Session is locked."))?;
        let (p, _) = store
            .create_profile(trimmed, preferred_lang)
            .map_err(|e| IpcError::new("STORAGE_ERROR", e.to_string()))?;
        Ok(FamilyProfileDto {
            id: p.id.as_str().to_string(),
            display_name: p.display_name,
            preferred_lang: p.preferred_lang,
            is_active_session: false,
            created_at: p.created_at,
        })
    }
}

fn extract_last4_hint(text: Option<&str>) -> Option<String> {
    let raw = text?;
    // Ignore 4-digit calendar years (1900..=2099) so FY filenames don't become fake account numbers.
    let mut digits = String::new();
    let mut candidates = Vec::new();
    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            if digits.len() >= 4 {
                candidates.push(std::mem::take(&mut digits));
            } else {
                digits.clear();
            }
        }
    }
    if digits.len() >= 4 {
        candidates.push(digits);
    }
    for c in candidates {
        let tail = &c[c.len() - 4..];
        if c.len() == 4 {
            if let Ok(year) = tail.parse::<u32>() {
                if (1990..=2099).contains(&year) {
                    continue;
                }
            }
        }
        return Some(tail.to_string());
    }
    None
}

fn map_stored_reminder(r: &StoredReminder) -> ReminderItem {
    let due_date = NaiveDate::parse_from_str(&r.due_date, "%Y-%m-%d")
        .unwrap_or_else(|_| chrono::Utc::now().date_naive());
    let status = match r.status.as_str() {
        "done" => ReminderStatus::Done,
        "dismissed" => ReminderStatus::Dismissed,
        _ => ReminderStatus::Open,
    };
    let previous_status = r.previous_status.as_deref().map(|s| match s {
        "done" => ReminderStatus::Done,
        "dismissed" => ReminderStatus::Dismissed,
        _ => ReminderStatus::Open,
    });
    ReminderItem {
        id: r.id.clone(),
        reminder_type: ReminderType::OtherIncome,
        title: r.title.clone(),
        due_date,
        amount_paise: r.amount_paise,
        recurrence: r.recurrence.clone(),
        source_label: r.source_label.clone(),
        status,
        previous_status,
    }
}

fn map_period_txns(raw: &[StoredTransaction], fallback: NaiveDate) -> Vec<LedgerEntry> {
    raw.iter()
        .map(|t| LedgerEntry {
            id: t.id.clone(),
            txn_date: NaiveDate::parse_from_str(&t.txn_date, "%Y-%m-%d").unwrap_or(fallback),
            amount_paise: t.amount_paise,
            category: t.category.clone().unwrap_or_else(|| "Other".into()),
            is_transfer_excluded: t.is_transfer_excluded,
            record_kind: match t.record_kind.as_str() {
                "entered_by_you" => RecordKind::EnteredByYou,
                "estimate" => RecordKind::Estimate,
                "to_verify" => RecordKind::ToVerify,
                _ => RecordKind::Statement,
            },
            source_doc: if t.record_kind == "entered_by_you" {
                "entered by you".into()
            } else {
                "statement".into()
            },
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EncryptedBackupEnvelope {
    format: String,
    created_at: String,
    sha256_hex: String,
    db_hex: String,
    keystore_hex: String,
}

fn auto_lock_duration(minutes: &str) -> Duration {
    match minutes.trim() {
        "5" => Duration::from_secs(5 * 60),
        "15" => Duration::from_secs(15 * 60),
        "30" => Duration::from_secs(30 * 60),
        "never" => Duration::from_secs(365 * 24 * 60 * 60),
        _ => Duration::from_secs(DEFAULT_SESSION_TTL_SECS),
    }
}

fn map_account_summaries(raw: &[AccountSummary], today: NaiveDate) -> Vec<AccountSnapshot> {
    raw.iter()
        .map(|a| AccountSnapshot {
            id: a.id.as_str().to_string(),
            display_name: a.display_name.clone(),
            institution: a.institution.clone(),
            last4: a.last4.clone(),
            account_type: match a.account_type.as_str() {
                "current" => AccountType::Current,
                "fd" => AccountType::Fd,
                "rd" => AccountType::Rd,
                "post_office" => AccountType::PostOffice,
                "bond" => AccountType::Bond,
                "mutual_fund" => AccountType::MutualFund,
                "shares" => AccountType::Shares,
                "nps" => AccountType::Nps,
                "gold" => AccountType::Gold,
                "ppf_sukanya" => AccountType::PpfSukanya,
                "epf" => AccountType::Epf,
                "insurance" => AccountType::Insurance,
                "loan" => AccountType::Loan,
                "credit_card" => AccountType::CreditCard,
                "other" => AccountType::Other,
                _ => AccountType::Savings,
            },
            latest_value: a.latest_value_paise.unwrap_or(MoneyPaise::ZERO),
            invested_value: None,
            as_of_date: today,
            record_kind: match a.record_kind.as_str() {
                "entered_by_you" => RecordKind::EnteredByYou,
                "estimate" => RecordKind::Estimate,
                "to_verify" => RecordKind::ToVerify,
                _ => RecordKind::Statement,
            },
            source_doc: if a.record_kind == "entered_by_you" {
                "entered by you".into()
            } else {
                "statement".into()
            },
        })
        .collect()
}
