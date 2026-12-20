//! Encrypted SQLCipher storage repository for Paisa Saathi.
//!
//! Guarantees:
//! - Database encrypted at rest with SQLCipher using the unwrapped 256-bit DEK.
//! - Foreign keys, WAL mode, synchronous=FULL, and secure_delete=ON enforced.
//! - All financial reads/writes are strictly scoped by `ProfileId`.
//! - Every important mutation records an append-only audit event inside the same transaction.

pub mod migrations;

use chrono::Utc;
use ps_domain::{
    AccountId, AccountType, AuditEventId, MaskedLast4, MoneyPaise, Profile, ProfileId,
    RecordKind, TextSize, UndoGroupId, ViewMode,
};
use ps_security::SecretKey;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("migration error: {0}")]
    Migration(#[from] migrations::MigrationError),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("profile not found")]
    NotFound,
    #[error("unauthorized profile access")]
    Unauthorized,
    #[error("nothing to undo for group")]
    NothingToUndo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: AuditEventId,
    pub profile_id: ProfileId,
    pub actor_profile_id: ProfileId,
    pub undo_group_id: UndoGroupId,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub before_json: Option<String>,
    pub after_json: Option<String>,
    pub undone_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSummary {
    pub id: AccountId,
    pub profile_id: ProfileId,
    pub institution: String,
    pub display_name: String,
    pub last4: String,
    pub account_type: String,
    pub latest_value_paise: Option<MoneyPaise>,
    pub record_kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredTransaction {
    pub id: String,
    pub profile_id: String,
    pub account_id: String,
    pub txn_date: String,
    pub description: String,
    pub amount_paise: MoneyPaise,
    pub running_balance_paise: Option<MoneyPaise>,
    pub category: Option<String>,
    pub reference_no: Option<String>,
    pub record_kind: String,
    pub is_transfer_excluded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredReminder {
    pub id: String,
    pub profile_id: String,
    pub reminder_type: String,
    pub title: String,
    pub due_date: String,
    pub amount_paise: Option<MoneyPaise>,
    pub recurrence: Option<String>,
    pub source_label: String,
    pub status: String,
    pub previous_status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewSourceTxnRow {
    pub page_num: i64,
    pub row_num: i64,
    pub raw_json: String,
    pub txn_date: String,
    pub description: String,
    pub amount_paise: MoneyPaise,
    pub running_balance_paise: Option<MoneyPaise>,
    pub reference_no: Option<String>,
    pub category: Option<String>,
    pub row_fingerprint: String,
    pub occurrence_ordinal: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredLockerMeta {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub doc_type: String,
    pub institution: String,
    pub linked_account_id: Option<String>,
    pub document_date: String,
    pub keywords: String,
    pub blob_filename: String,
    pub nonce: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct NewFdRow {
    pub fd_number: Option<String>,
    pub institution: Option<String>,
    pub principal_paise: Option<MoneyPaise>,
    pub interest_rate_bps: Option<u32>,
    pub start_date: Option<String>,
    pub maturity_date: Option<String>,
    pub maturity_amount_paise: Option<MoneyPaise>,
    pub interest_payout: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewInterestCertRow {
    pub institution: Option<String>,
    pub financial_year: Option<String>,
    pub interest_paise: Option<MoneyPaise>,
    pub tds_paise: Option<MoneyPaise>,
}

#[derive(Debug, Clone)]
pub struct NewMutualFundRow {
    pub scheme_name: String,
    pub rta: Option<String>,
    pub entry_kind: String,
    pub txn_date: Option<String>,
    pub units_dec: Option<String>,
    pub nav_dec: Option<String>,
    pub cost_paise: Option<MoneyPaise>,
    pub market_value_paise: Option<MoneyPaise>,
}

#[derive(Debug, Clone)]
pub struct NewShareRow {
    pub symbol: String,
    pub entry_kind: String,
    pub trade_date: Option<String>,
    pub quantity_dec: Option<String>,
    pub price_dec: Option<String>,
    pub cost_paise: Option<MoneyPaise>,
    pub current_value_paise: Option<MoneyPaise>,
    pub reference_no: Option<String>,
}

pub struct EncryptedStore {
    conn: Connection,
}

impl EncryptedStore {
    /// Open (or create) an encrypted SQLCipher database and apply migrations.
    pub fn open_encrypted(path: &Path, dek: &SecretKey) -> Result<Self, StorageError> {
        let mut conn = Connection::open(path)?;
        let hex_key = dek.to_sqlcipher_hex();
        conn.pragma_update(None, "key", format!("x'{hex_key}'"))?;
        // Verify the key works immediately (fails fast if wrong key or corrupted file).
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get::<_, i64>(0))?;
        Self::configure_and_migrate(&mut conn)?;
        Ok(Self { conn })
    }

    fn configure_and_migrate(conn: &mut Connection) -> Result<(), StorageError> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = FULL;
             PRAGMA secure_delete = ON;",
        )?;
        migrations::run_migrations(conn)?;
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64, StorageError> {
        let v: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )?;
        Ok(v)
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Create a new profile and emit its creation audit event atomically.
    pub fn create_profile(
        &mut self,
        display_name: &str,
        preferred_lang: &str,
    ) -> Result<(Profile, UndoGroupId), StorageError> {
        let now = Utc::now().to_rfc3339();
        let profile = Profile {
            id: ProfileId::new(),
            display_name: display_name.trim().to_string(),
            preferred_lang: preferred_lang.to_string(),
            view_mode: ViewMode::Simple,
            text_size: TextSize::Large,
            created_at: now.clone(),
        };
        let undo_group = UndoGroupId::new();
        let audit_id = AuditEventId::new();
        let after_json = serde_json::to_string(&profile)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO profiles (id, display_name, preferred_lang, view_mode, text_size, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                profile.id.as_str(),
                profile.display_name,
                profile.preferred_lang,
                profile.view_mode.as_db_str(),
                profile.text_size.as_db_str(),
                profile.created_at
            ],
        )?;
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'profile.create', 'profile', ?2, NULL, ?4, ?5)",
            params![audit_id.as_str(), profile.id.as_str(), undo_group.as_str(), after_json, now],
        )?;
        tx.commit()?;
        Ok((profile, undo_group))
    }

    pub fn list_profiles(&self) -> Result<Vec<Profile>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, display_name, preferred_lang, view_mode, text_size, created_at
             FROM profiles WHERE archived_at IS NULL ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Profile {
                id: ProfileId::from_string(row.get::<_, String>(0)?),
                display_name: row.get(1)?,
                preferred_lang: row.get(2)?,
                view_mode: ViewMode::from_db_str(&row.get::<_, String>(3)?),
                text_size: TextSize::from_db_str(&row.get::<_, String>(4)?),
                created_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn get_profile(&self, profile_id: &ProfileId) -> Result<Profile, StorageError> {
        self.conn
            .query_row(
                "SELECT id, display_name, preferred_lang, view_mode, text_size, created_at
                 FROM profiles WHERE id = ?1 AND archived_at IS NULL",
                params![profile_id.as_str()],
                |row| {
                    Ok(Profile {
                        id: ProfileId::from_string(row.get::<_, String>(0)?),
                        display_name: row.get(1)?,
                        preferred_lang: row.get(2)?,
                        view_mode: ViewMode::from_db_str(&row.get::<_, String>(3)?),
                        text_size: TextSize::from_db_str(&row.get::<_, String>(4)?),
                        created_at: row.get(5)?,
                    })
                },
            )
            .optional()?
            .ok_or(StorageError::NotFound)
    }

    /// Update profile preferences atomically with full before/after audit state.
    pub fn update_profile_preferences(
        &mut self,
        profile_id: &ProfileId,
        preferred_lang: &str,
        view_mode: ViewMode,
        text_size: TextSize,
    ) -> Result<(Profile, UndoGroupId), StorageError> {
        let before = self.get_profile(profile_id)?;
        let mut after = before.clone();
        after.preferred_lang = preferred_lang.to_string();
        after.view_mode = view_mode;
        after.text_size = text_size;

        let now = Utc::now().to_rfc3339();
        let undo_group = UndoGroupId::new();
        let audit_id = AuditEventId::new();
        let before_json = serde_json::to_string(&before)?;
        let after_json = serde_json::to_string(&after)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE profiles SET preferred_lang = ?1, view_mode = ?2, text_size = ?3 WHERE id = ?4",
            params![
                after.preferred_lang,
                after.view_mode.as_db_str(),
                after.text_size.as_db_str(),
                profile_id.as_str()
            ],
        )?;
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'profile.update_prefs', 'profile', ?2, ?4, ?5, ?6)",
            params![
                audit_id.as_str(),
                profile_id.as_str(),
                undo_group.as_str(),
                before_json,
                after_json,
                now
            ],
        )?;
        tx.commit()?;
        Ok((after, undo_group))
    }

    /// Undo the latest reversible profile preference update inside an audit group.
    pub fn undo_profile_preferences(&mut self, profile_id: &ProfileId, undo_group: &UndoGroupId) -> Result<Profile, StorageError> {
        let row: Option<(String, Option<String>, Option<String>)> = self
            .conn
            .query_row(
                "SELECT id, before_json, undone_at FROM audit_events
                 WHERE profile_id = ?1 AND undo_group_id = ?2 AND action = 'profile.update_prefs'",
                params![profile_id.as_str(), undo_group.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;

        let (event_id, before_json, undone_at) = row.ok_or(StorageError::NothingToUndo)?;
        if undone_at.is_some() {
            return Err(StorageError::NothingToUndo);
        }
        let before: Profile = serde_json::from_str(&before_json.ok_or(StorageError::NothingToUndo)?)?;
        let now = Utc::now().to_rfc3339();

        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE profiles SET preferred_lang = ?1, view_mode = ?2, text_size = ?3 WHERE id = ?4",
            params![
                before.preferred_lang,
                before.view_mode.as_db_str(),
                before.text_size.as_db_str(),
                profile_id.as_str()
            ],
        )?;
        tx.execute(
            "UPDATE audit_events SET undone_at = ?1 WHERE id = ?2",
            params![now, event_id],
        )?;
        tx.commit()?;
        Ok(before)
    }

    /// Insert an account strictly scoped to `profile_id` with audit logging.
    pub fn create_account(
        &mut self,
        profile_id: &ProfileId,
        institution: &str,
        display_name: &str,
        last4: &MaskedLast4,
        account_type: AccountType,
        latest_value: Option<MoneyPaise>,
        record_kind: RecordKind,
    ) -> Result<AccountId, StorageError> {
        let id = AccountId::new();
        let now = Utc::now().to_rfc3339();
        let audit_id = AuditEventId::new();
        let undo_group = UndoGroupId::new();
        let summary = AccountSummary {
            id: id.clone(),
            profile_id: profile_id.clone(),
            institution: institution.to_string(),
            display_name: display_name.to_string(),
            last4: last4.as_str().to_string(),
            account_type: account_type.as_db_str().to_string(),
            latest_value_paise: latest_value,
            record_kind: record_kind.as_db_str().to_string(),
        };
        let after_json = serde_json::to_string(&summary)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO accounts
             (id, profile_id, institution, display_name, last4, account_type, latest_value_paise, record_kind, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id.as_str(),
                profile_id.as_str(),
                institution,
                display_name,
                last4.as_str(),
                account_type.as_db_str(),
                latest_value.map(|m| m.as_paise()),
                record_kind.as_db_str(),
                now
            ],
        )?;
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'account.create', 'account', ?4, NULL, ?5, ?6)",
            params![audit_id.as_str(), profile_id.as_str(), undo_group.as_str(), id.as_str(), after_json, now],
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// List accounts strictly scoped to the requesting profile (enforces NFR-11 isolation).
    pub fn list_accounts(&self, profile_id: &ProfileId) -> Result<Vec<AccountSummary>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, institution, display_name, last4, account_type, latest_value_paise, record_kind
             FROM accounts WHERE profile_id = ?1 AND merged_into_account_id IS NULL ORDER BY display_name ASC",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| {
            Ok(AccountSummary {
                id: AccountId::from_string(row.get::<_, String>(0)?),
                profile_id: ProfileId::from_string(row.get::<_, String>(1)?),
                institution: row.get(2)?,
                display_name: row.get(3)?,
                last4: row.get(4)?,
                account_type: row.get(5)?,
                latest_value_paise: row.get::<_, Option<i64>>(6)?.map(MoneyPaise),
                record_kind: row.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// List append-only audit events strictly scoped to `profile_id`.
    pub fn list_audit_events(&self, profile_id: &ProfileId) -> Result<Vec<AuditEvent>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id,
                    before_json, after_json, undone_at, created_at
             FROM audit_events WHERE profile_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| {
            Ok(AuditEvent {
                id: AuditEventId::from_string(row.get::<_, String>(0)?),
                profile_id: ProfileId::from_string(row.get::<_, String>(1)?),
                actor_profile_id: ProfileId::from_string(row.get::<_, String>(2)?),
                undo_group_id: UndoGroupId::from_string(row.get::<_, String>(3)?),
                action: row.get(4)?,
                entity_type: row.get(5)?,
                entity_id: row.get(6)?,
                before_json: row.get(7)?,
                after_json: row.get(8)?,
                undone_at: row.get(9)?,
                created_at: row.get(10)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// List SHA-256 fingerprints of all active (non-deleted) documents for a profile.
    pub fn list_document_fingerprints(&self, profile_id: &ProfileId) -> Result<Vec<String>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT sha256_hex FROM documents WHERE profile_id = ?1 AND deleted_at IS NULL",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Atomically persist an ingested document, immutable `source_rows`, active `transactions`,
    /// `transaction_sources` provenance links, optional closing balance update, and audit event.
    #[allow(clippy::too_many_arguments)]
    pub fn persist_document_bundle(
        &mut self,
        profile_id: &ProfileId,
        account_id: &AccountId,
        original_filename: &str,
        doc_kind: &str,
        institution: Option<&str>,
        sha256_hex: &str,
        byte_size: i64,
        latest_balance: Option<MoneyPaise>,
        latest_balance_date: Option<&str>,
        rows: &[NewSourceTxnRow],
    ) -> Result<(String, usize), StorageError> {
        let doc_id = uuid::Uuid::now_v7().to_string();
        let now = Utc::now().to_rfc3339();
        let undo_group = UndoGroupId::new();
        let audit_id = AuditEventId::new();
        let mut saved_count = 0usize;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO documents
             (id, profile_id, account_id, original_filename, doc_kind, institution, sha256_hex, byte_size, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'imported', ?9)",
            params![
                doc_id,
                profile_id.as_str(),
                account_id.as_str(),
                original_filename,
                doc_kind,
                institution,
                sha256_hex,
                byte_size,
                now
            ],
        )?;

        for row in rows {
            let source_row_id = uuid::Uuid::now_v7().to_string();
            let txn_id = uuid::Uuid::now_v7().to_string();
            let logical_key = format!(
                "{}:{}:{}",
                account_id.as_str(),
                row.row_fingerprint,
                row.occurrence_ordinal
            );
            tx.execute(
                "INSERT INTO source_rows
                 (id, profile_id, document_id, page_num, row_num, raw_json, raw_date, raw_amount_paise, raw_balance_paise, row_fingerprint, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    source_row_id,
                    profile_id.as_str(),
                    doc_id,
                    row.page_num,
                    row.row_num,
                    row.raw_json,
                    row.txn_date,
                    row.amount_paise.as_paise(),
                    row.running_balance_paise.map(|m| m.as_paise()),
                    row.row_fingerprint,
                    now
                ],
            )?;
            let inserted = tx.execute(
                "INSERT OR IGNORE INTO transactions
                 (id, profile_id, account_id, logical_txn_key, version, is_active, txn_date, description, amount_paise, running_balance_paise, category, reference_no, occurrence_ordinal, record_kind, is_transfer_excluded, created_at)
                 VALUES (?1, ?2, ?3, ?4, 1, 1, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'statement', 0, ?12)",
                params![
                    txn_id,
                    profile_id.as_str(),
                    account_id.as_str(),
                    logical_key,
                    row.txn_date,
                    row.description,
                    row.amount_paise.as_paise(),
                    row.running_balance_paise.map(|m| m.as_paise()),
                    row.category,
                    row.reference_no,
                    row.occurrence_ordinal,
                    now
                ],
            )?;
            if inserted > 0 {
                tx.execute(
                    "INSERT INTO transaction_sources (transaction_id, source_row_id, document_id)
                     VALUES (?1, ?2, ?3)",
                    params![txn_id, source_row_id, doc_id],
                )?;
                saved_count += 1;
            }
        }

        if let Some(bal) = latest_balance {
            tx.execute(
                "UPDATE accounts SET latest_value_paise = ?1, latest_value_date = ?2, record_kind = 'statement'
                 WHERE id = ?3 AND profile_id = ?4",
                params![bal.as_paise(), latest_balance_date, account_id.as_str(), profile_id.as_str()],
            )?;
        }

        let after_json = serde_json::json!({
            "document_id": doc_id,
            "filename": original_filename,
            "sha256_hex": sha256_hex,
            "transactions_saved": saved_count
        })
        .to_string();
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'document.import', 'document', ?4, NULL, ?5, ?6)",
            params![audit_id.as_str(), profile_id.as_str(), undo_group.as_str(), doc_id, after_json, now],
        )?;
        tx.commit()?;
        Ok((doc_id, saved_count))
    }

    /// List active transactions strictly scoped to `profile_id`.
    pub fn list_transactions(&self, profile_id: &ProfileId) -> Result<Vec<StoredTransaction>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, account_id, txn_date, description, amount_paise,
                    running_balance_paise, category, reference_no, record_kind, is_transfer_excluded
             FROM transactions
             WHERE profile_id = ?1 AND is_active = 1
             ORDER BY txn_date DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| {
            Ok(StoredTransaction {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                account_id: row.get(2)?,
                txn_date: row.get(3)?,
                description: row.get(4)?,
                amount_paise: MoneyPaise(row.get(5)?),
                running_balance_paise: row.get::<_, Option<i64>>(6)?.map(MoneyPaise),
                category: row.get(7)?,
                reference_no: row.get(8)?,
                record_kind: row.get(9)?,
                is_transfer_excluded: row.get::<_, i64>(10)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Persist a manually entered cash income/expense tagged strictly as `entered_by_you`.
    #[allow(clippy::too_many_arguments)]
    pub fn record_manual_cash_entry(
        &mut self,
        profile_id: &ProfileId,
        account_id: &AccountId,
        txn_date: &str,
        description: &str,
        amount_paise: MoneyPaise,
        category: &str,
    ) -> Result<StoredTransaction, StorageError> {
        let txn_id = uuid::Uuid::now_v7().to_string();
        let now = Utc::now().to_rfc3339();
        let logical_key = format!("manual:{}:{}", account_id.as_str(), txn_id);
        let undo_group = UndoGroupId::new();
        let audit_id = AuditEventId::new();

        let txn = StoredTransaction {
            id: txn_id.clone(),
            profile_id: profile_id.as_str().to_string(),
            account_id: account_id.as_str().to_string(),
            txn_date: txn_date.to_string(),
            description: description.to_string(),
            amount_paise,
            running_balance_paise: None,
            category: Some(category.to_string()),
            reference_no: None,
            record_kind: "entered_by_you".to_string(),
            is_transfer_excluded: false,
        };
        let after_json = serde_json::to_string(&txn)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO transactions
             (id, profile_id, account_id, logical_txn_key, version, is_active, txn_date, description, amount_paise, running_balance_paise, category, reference_no, occurrence_ordinal, record_kind, is_transfer_excluded, created_at)
             VALUES (?1, ?2, ?3, ?4, 1, 1, ?5, ?6, ?7, NULL, ?8, NULL, 1, 'entered_by_you', 0, ?9)",
            params![
                txn_id,
                profile_id.as_str(),
                account_id.as_str(),
                logical_key,
                txn_date,
                description,
                amount_paise.as_paise(),
                category,
                now
            ],
        )?;
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'transaction.manual_cash', 'transaction', ?4, NULL, ?5, ?6)",
            params![audit_id.as_str(), profile_id.as_str(), undo_group.as_str(), txn_id, after_json, now],
        )?;
        tx.commit()?;
        Ok(txn)
    }

    /// Create a persistent reminder inside SQLCipher with audit logging.
    #[allow(clippy::too_many_arguments)]
    pub fn create_reminder(
        &mut self,
        profile_id: &ProfileId,
        reminder_type: &str,
        title: &str,
        due_date: &str,
        amount_paise: Option<MoneyPaise>,
        recurrence: Option<&str>,
        source_label: &str,
    ) -> Result<StoredReminder, StorageError> {
        let id = uuid::Uuid::now_v7().to_string();
        let now = Utc::now().to_rfc3339();
        let rem = StoredReminder {
            id: id.clone(),
            profile_id: profile_id.as_str().to_string(),
            reminder_type: reminder_type.to_string(),
            title: title.to_string(),
            due_date: due_date.to_string(),
            amount_paise,
            recurrence: recurrence.map(|s| s.to_string()),
            source_label: source_label.to_string(),
            status: "open".to_string(),
            previous_status: None,
        };
        let undo_group = UndoGroupId::new();
        let audit_id = AuditEventId::new();
        let after_json = serde_json::to_string(&rem)?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO reminders
             (id, profile_id, reminder_type, title, due_date, amount_paise, recurrence, source_label, status, previous_status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'open', NULL, ?9)",
            params![
                id,
                profile_id.as_str(),
                reminder_type,
                title,
                due_date,
                amount_paise.map(|m| m.as_paise()),
                recurrence,
                source_label,
                now
            ],
        )?;
        tx.execute(
            "INSERT INTO audit_events
             (id, profile_id, actor_profile_id, undo_group_id, action, entity_type, entity_id, before_json, after_json, created_at)
             VALUES (?1, ?2, ?2, ?3, 'reminder.create', 'reminder', ?4, NULL, ?5, ?6)",
            params![audit_id.as_str(), profile_id.as_str(), undo_group.as_str(), id, after_json, now],
        )?;
        tx.commit()?;
        Ok(rem)
    }

    pub fn list_reminders(&self, profile_id: &ProfileId) -> Result<Vec<StoredReminder>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, reminder_type, title, due_date, amount_paise, recurrence,
                    source_label, status, previous_status
             FROM reminders WHERE profile_id = ?1 ORDER BY due_date ASC",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| {
            Ok(StoredReminder {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                reminder_type: row.get(2)?,
                title: row.get(3)?,
                due_date: row.get(4)?,
                amount_paise: row.get::<_, Option<i64>>(5)?.map(MoneyPaise),
                recurrence: row.get(6)?,
                source_label: row.get(7)?,
                status: row.get(8)?,
                previous_status: row.get(9)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn toggle_reminder_done(
        &mut self,
        profile_id: &ProfileId,
        reminder_id: &str,
    ) -> Result<StoredReminder, StorageError> {
        let current: Option<(String, Option<String>)> = self
            .conn
            .query_row(
                "SELECT status, previous_status FROM reminders WHERE id = ?1 AND profile_id = ?2",
                params![reminder_id, profile_id.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (status, prev) = current.ok_or(StorageError::NotFound)?;
        let (new_status, new_prev) = if status == "done" {
            (prev.unwrap_or_else(|| "open".to_string()), Some("done".to_string()))
        } else {
            ("done".to_string(), Some(status))
        };
        self.conn.execute(
            "UPDATE reminders SET status = ?1, previous_status = ?2 WHERE id = ?3 AND profile_id = ?4",
            params![new_status, new_prev, reminder_id, profile_id.as_str()],
        )?;
        self.list_reminders(profile_id)?
            .into_iter()
            .find(|r| r.id == reminder_id)
            .ok_or(StorageError::NotFound)
    }

    /// Persist category rules JSON inside the encrypted SQLCipher `rules` table (no plaintext file).
    pub fn save_category_rules_json(&mut self, profile_id: &ProfileId, rules_json: &str) -> Result<(), StorageError> {
        let now = Utc::now().to_rfc3339();
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM rules WHERE profile_id = ?1 AND rule_kind = 'category'",
            params![profile_id.as_str()],
        )?;
        tx.execute(
            "INSERT INTO rules (id, profile_id, rule_kind, priority, condition_json, result_json, enabled, version, is_builtin, updated_at)
             VALUES (?1, ?2, 'category', 0, '{}', ?3, 1, 1, 0, ?4)",
            params![format!("catset_{}", profile_id.as_str()), profile_id.as_str(), rules_json, now],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Load category rules JSON from the encrypted SQLCipher `rules` table.
    pub fn load_category_rules_json(&self, profile_id: &ProfileId) -> Result<Option<String>, StorageError> {
        self.conn
            .query_row(
                "SELECT result_json FROM rules WHERE profile_id = ?1 AND rule_kind = 'category' LIMIT 1",
                params![profile_id.as_str()],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(Into::into)
    }

    /// Insert encrypted Locker item metadata into SQLCipher (`locker_items`).
    pub fn save_locker_meta(&mut self, meta: &StoredLockerMeta) -> Result<(), StorageError> {
        let now = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR REPLACE INTO locker_items
             (id, profile_id, title, doc_type, institution, linked_account_id, document_date, keywords, blob_filename, nonce, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                meta.id,
                meta.profile_id,
                meta.title,
                meta.doc_type,
                meta.institution,
                meta.linked_account_id,
                meta.document_date,
                meta.keywords,
                meta.blob_filename,
                meta.nonce,
                now
            ],
        )?;
        Ok(())
    }

    pub fn list_locker_meta(&self, profile_id: &ProfileId) -> Result<Vec<StoredLockerMeta>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, profile_id, title, doc_type, institution, linked_account_id,
                    document_date, keywords, blob_filename, nonce
             FROM locker_items WHERE profile_id = ?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(params![profile_id.as_str()], |row| {
            Ok(StoredLockerMeta {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                title: row.get(2)?,
                doc_type: row.get(3)?,
                institution: row.get(4)?,
                linked_account_id: row.get(5)?,
                document_date: row.get(6)?,
                keywords: row.get(7)?,
                blob_filename: row.get(8)?,
                nonce: row.get(9)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_locker_meta(&mut self, profile_id: &ProfileId, doc_id: &str) -> Result<Option<String>, StorageError> {
        let blob: Option<String> = self
            .conn
            .query_row(
                "SELECT blob_filename FROM locker_items WHERE id = ?1 AND profile_id = ?2",
                params![doc_id, profile_id.as_str()],
                |r| r.get(0),
            )
            .optional()?;
        if blob.is_some() {
            self.conn.execute(
                "DELETE FROM locker_items WHERE id = ?1 AND profile_id = ?2",
                params![doc_id, profile_id.as_str()],
            )?;
        }
        Ok(blob)
    }

    /// Sum principal of FD records maturing between `today` and `today + days` (inclusive).
    pub fn sum_fds_maturing_within(
        &self,
        profile_id: &ProfileId,
        start_date: &str,
        end_date: &str,
    ) -> Result<MoneyPaise, StorageError> {
        let sum: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(principal_paise), 0)
             FROM fd_records
             WHERE profile_id = ?1 AND maturity_date IS NOT NULL
               AND maturity_date >= ?2 AND maturity_date <= ?3",
            params![profile_id.as_str(), start_date, end_date],
            |r| r.get(0),
        )?;
        Ok(MoneyPaise(sum))
    }

    /// Persist structured FD, interest certificate, mutual fund, and share rows atomically.
    #[allow(clippy::too_many_arguments)]
    pub fn persist_structured_records(
        &mut self,
        profile_id: &ProfileId,
        document_id: &str,
        fds: &[NewFdRow],
        icerts: &[NewInterestCertRow],
        mfs: &[NewMutualFundRow],
        shares: &[NewShareRow],
    ) -> Result<usize, StorageError> {
        let now = Utc::now().to_rfc3339();
        let tx = self.conn.transaction()?;
        let mut total = 0usize;

        for fd in fds {
            tx.execute(
                "INSERT INTO fd_records
                 (id, profile_id, document_id, fd_number, institution, principal_paise, interest_rate_bps, start_date, maturity_date, maturity_amount_paise, interest_payout, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    uuid::Uuid::now_v7().to_string(),
                    profile_id.as_str(),
                    document_id,
                    fd.fd_number,
                    fd.institution,
                    fd.principal_paise.map(|m| m.as_paise()),
                    fd.interest_rate_bps.map(|v| v as i64),
                    fd.start_date,
                    fd.maturity_date,
                    fd.maturity_amount_paise.map(|m| m.as_paise()),
                    fd.interest_payout,
                    now
                ],
            )?;
            total += 1;
        }
        for ic in icerts {
            tx.execute(
                "INSERT INTO interest_certificates
                 (id, profile_id, document_id, institution, financial_year, interest_paise, tds_paise, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    uuid::Uuid::now_v7().to_string(),
                    profile_id.as_str(),
                    document_id,
                    ic.institution,
                    ic.financial_year,
                    ic.interest_paise.map(|m| m.as_paise()),
                    ic.tds_paise.map(|m| m.as_paise()),
                    now
                ],
            )?;
            total += 1;
        }
        for mf in mfs {
            tx.execute(
                "INSERT INTO mutual_fund_entries
                 (id, profile_id, document_id, scheme_name, rta, entry_kind, txn_date, units_dec, nav_dec, cost_paise, market_value_paise, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    uuid::Uuid::now_v7().to_string(),
                    profile_id.as_str(),
                    document_id,
                    mf.scheme_name,
                    mf.rta,
                    mf.entry_kind,
                    mf.txn_date,
                    mf.units_dec,
                    mf.nav_dec,
                    mf.cost_paise.map(|m| m.as_paise()),
                    mf.market_value_paise.map(|m| m.as_paise()),
                    now
                ],
            )?;
            total += 1;
        }
        for sh in shares {
            tx.execute(
                "INSERT INTO share_entries
                 (id, profile_id, document_id, symbol, entry_kind, trade_date, quantity_dec, price_dec, cost_paise, current_value_paise, reference_no, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    uuid::Uuid::now_v7().to_string(),
                    profile_id.as_str(),
                    document_id,
                    sh.symbol,
                    sh.entry_kind,
                    sh.trade_date,
                    sh.quantity_dec,
                    sh.price_dec,
                    sh.cost_paise.map(|m| m.as_paise()),
                    sh.current_value_paise.map(|m| m.as_paise()),
                    sh.reference_no,
                    now
                ],
            )?;
            total += 1;
        }
        tx.commit()?;
        Ok(total)
    }

    pub fn get_vault_setting(&self, key: &str) -> Result<Option<String>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM vault_settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_vault_setting(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO vault_settings (key, value, updated_at)
             VALUES (?1, ?2, datetime('now'))
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn update_transaction_category(
        &self,
        profile_id: &ProfileId,
        txn_id: &str,
        category: &str,
    ) -> Result<bool, StorageError> {
        let updated = self.conn.execute(
            "UPDATE transactions SET category = ?1 WHERE id = ?2 AND profile_id = ?3",
            params![category.trim(), txn_id, profile_id.as_str()],
        )?;
        Ok(updated > 0)
    }

    pub fn apply_category_rules_bulk(
        &mut self,
        profile_id: &ProfileId,
        rules: &[(String, String)], // (lowercase keyword, target_category) ordered by priority
    ) -> Result<usize, StorageError> {
        if rules.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction()?;
        let rows: Vec<(String, String, Option<String>)> = {
            let mut stmt = tx.prepare(
                "SELECT id, description, category FROM transactions WHERE profile_id = ?1",
            )?;
            let iter = stmt.query_map(params![profile_id.as_str()], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?;
            let mut out = Vec::new();
            for item in iter {
                out.push(item?);
            }
            out
        };

        let mut changed = 0usize;
        for (id, desc, current_cat) in rows {
            let desc_low = desc.to_lowercase();
            if let Some((_, target)) = rules.iter().find(|(kw, _)| !kw.is_empty() && desc_low.contains(kw.as_str())) {
                if current_cat.as_deref() != Some(target.as_str()) {
                    tx.execute(
                        "UPDATE transactions SET category = ?1 WHERE id = ?2 AND profile_id = ?3",
                        params![target, id, profile_id.as_str()],
                    )?;
                    changed += 1;
                }
            }
        }
        tx.commit()?;
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn encrypted_db_rejects_wrong_key_and_runs_migrations() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("paisa_saathi.db");
        let good_key = SecretKey::random();
        let wrong_key = SecretKey::random();

        {
            let store = EncryptedStore::open_encrypted(&db_path, &good_key).unwrap();
            assert_eq!(store.schema_version().unwrap(), migrations::LATEST_SCHEMA_VERSION);
        }

        // Opening with wrong key must fail immediately.
        assert!(EncryptedStore::open_encrypted(&db_path, &wrong_key).is_err());

        // Raw file must NOT be readable as plain SQLite.
        let raw_bytes = std::fs::read(&db_path).unwrap();
        assert!(!raw_bytes.starts_with(b"SQLite format 3\0"));
    }

    #[test]
    fn migration_rollback_and_reapply_work_cleanly() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("migrate.db");
        let key = SecretKey::random();
        let mut store = EncryptedStore::open_encrypted(&db_path, &key).unwrap();
        assert_eq!(store.schema_version().unwrap(), migrations::LATEST_SCHEMA_VERSION);
        migrations::rollback_to_v0(store.conn_mut()).unwrap();
        assert_eq!(store.schema_version().unwrap(), 0);
        migrations::run_migrations(store.conn_mut()).unwrap();
        assert_eq!(store.schema_version().unwrap(), migrations::LATEST_SCHEMA_VERSION);
    }

    #[test]
    fn profile_isolation_enforced_strictly() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("iso.db");
        let key = SecretKey::random();
        let mut store = EncryptedStore::open_encrypted(&db_path, &key).unwrap();

        let (p1, _) = store.create_profile("Asha", "hi").unwrap();
        let (p2, _) = store.create_profile("Rohan", "en").unwrap();

        let last4 = MaskedLast4::new("1234").unwrap();
        store
            .create_account(
                &p1.id,
                "State Bank",
                "Pension Account",
                &last4,
                AccountType::Savings,
                Some(MoneyPaise::from_rupees(50_000).unwrap()),
                RecordKind::EnteredByYou,
            )
            .unwrap();

        assert_eq!(store.list_accounts(&p1.id).unwrap().len(), 1);
        assert_eq!(store.list_accounts(&p2.id).unwrap().len(), 0);
        assert_eq!(store.list_audit_events(&p2.id).unwrap().len(), 1); // only p2's own create event
    }

    #[test]
    fn audit_events_are_append_only_and_source_rows_immutable() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("immut.db");
        let key = SecretKey::random();
        let mut store = EncryptedStore::open_encrypted(&db_path, &key).unwrap();
        let (p, _) = store.create_profile("Asha", "en").unwrap();

        // Attempt to tamper with audit_events action must be aborted by trigger.
        let res = store.conn().execute(
            "UPDATE audit_events SET action = 'tampered' WHERE profile_id = ?1",
            params![p.id.as_str()],
        );
        assert!(res.is_err());

        // Insert a document + source_row and confirm UPDATE is blocked by trigger.
        store
            .conn()
            .execute(
                "INSERT INTO documents (id, profile_id, original_filename, doc_kind, sha256_hex, byte_size, status, created_at)
                 VALUES ('d1', ?1, 's.csv', 'bank_stmt', 'abc', 10, 'saved', '2026-01-01T00:00:00Z')",
                params![p.id.as_str()],
            )
            .unwrap();
        store
            .conn()
            .execute(
                "INSERT INTO source_rows (id, profile_id, document_id, page_num, row_num, raw_json, row_fingerprint, created_at)
                 VALUES ('sr1', ?1, 'd1', 1, 1, '{}', 'fp1', '2026-01-01T00:00:00Z')",
                params![p.id.as_str()],
            )
            .unwrap();
        let upd = store
            .conn()
            .execute("UPDATE source_rows SET raw_json = '{\"x\":1}' WHERE id = 'sr1'", []);
        assert!(upd.is_err());
    }

    #[test]
    fn preference_update_and_undo_restore_exact_state() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("undo.db");
        let key = SecretKey::random();
        let mut store = EncryptedStore::open_encrypted(&db_path, &key).unwrap();
        let (p, _) = store.create_profile("Meera", "en").unwrap();

        let (updated, undo_group) = store
            .update_profile_preferences(&p.id, "hi", ViewMode::Detailed, TextSize::ExtraLarge)
            .unwrap();
        assert_eq!(updated.preferred_lang, "hi");
        assert_eq!(updated.view_mode, ViewMode::Detailed);
        assert_eq!(updated.text_size, TextSize::ExtraLarge);

        let restored = store.undo_profile_preferences(&p.id, &undo_group).unwrap();
        assert_eq!(restored.preferred_lang, "en");
        assert_eq!(restored.view_mode, ViewMode::Simple);
        assert_eq!(restored.text_size, TextSize::Large);

        // Second undo on same group must fail cleanly.
        assert!(store.undo_profile_preferences(&p.id, &undo_group).is_err());
    }
}
