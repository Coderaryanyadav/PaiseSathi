//! Versioned SQLCipher database schema and migrations for Paisa Saathi.

use rusqlite::Connection;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
}

pub const LATEST_SCHEMA_VERSION: i64 = 4;

/// Apply all pending schema migrations transactionally.
pub fn run_migrations(conn: &mut Connection) -> Result<(), MigrationError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    let current: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if current < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_V1_UP)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (1, datetime('now'))",
            [],
        )?;
        tx.commit()?;
    }

    if current < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_V2_UP)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (2, datetime('now'))",
            [],
        )?;
        tx.commit()?;
    }

    if current < 3 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_V3_UP)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (3, datetime('now'))",
            [],
        )?;
        tx.commit()?;
    }

    if current < 4 {
        let tx = conn.transaction()?;
        tx.execute_batch(MIGRATION_V4_UP)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (4, datetime('now'))",
            [],
        )?;
        tx.commit()?;
    }

    Ok(())
}

/// Roll back all migrations to v0 (used in migration/rollback verification tests).
pub fn rollback_to_v0(conn: &mut Connection) -> Result<(), MigrationError> {
    let tx = conn.transaction()?;
    tx.execute_batch(MIGRATION_V4_DOWN)?;
    tx.execute_batch(MIGRATION_V3_DOWN)?;
    tx.execute_batch(MIGRATION_V2_DOWN)?;
    tx.execute_batch(MIGRATION_V1_DOWN)?;
    tx.execute("DELETE FROM schema_migrations WHERE version >= 1", [])?;
    tx.commit()?;
    Ok(())
}

const MIGRATION_V1_UP: &str = r#"
CREATE TABLE profiles (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    preferred_lang TEXT NOT NULL DEFAULT 'en',
    view_mode TEXT NOT NULL DEFAULT 'simple' CHECK (view_mode IN ('simple', 'detailed')),
    text_size TEXT NOT NULL DEFAULT 'large' CHECK (text_size IN ('normal', 'large', 'extra_large')),
    created_at TEXT NOT NULL,
    archived_at TEXT
);

CREATE TABLE consents (
    id TEXT PRIMARY KEY,
    owner_profile_id TEXT NOT NULL REFERENCES profiles(id),
    grantee_profile_id TEXT NOT NULL REFERENCES profiles(id),
    scope TEXT NOT NULL CHECK (scope IN ('view_combined', 'manage_assisted')),
    granted_at TEXT NOT NULL,
    revoked_at TEXT,
    audit_event_id TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_consents_active
    ON consents(owner_profile_id, grantee_profile_id, scope)
    WHERE revoked_at IS NULL;

CREATE TABLE accounts (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    institution TEXT NOT NULL,
    display_name TEXT NOT NULL,
    last4 TEXT NOT NULL CHECK (length(last4) <= 4),
    account_type TEXT NOT NULL,
    type_confirmed INTEGER NOT NULL DEFAULT 0,
    latest_value_paise INTEGER,
    latest_value_date TEXT,
    record_kind TEXT NOT NULL CHECK (record_kind IN ('statement', 'entered_by_you', 'estimate', 'to_verify')),
    joint_group_id TEXT,
    merged_into_account_id TEXT REFERENCES accounts(id),
    created_at TEXT NOT NULL
);

CREATE INDEX idx_accounts_profile_type ON accounts(profile_id, account_type);
CREATE INDEX idx_accounts_inst_last4 ON accounts(profile_id, institution, last4);

CREATE TABLE documents (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    account_id TEXT REFERENCES accounts(id),
    original_filename TEXT NOT NULL,
    doc_kind TEXT NOT NULL,
    institution TEXT,
    period_start TEXT,
    period_end TEXT,
    sha256_hex TEXT NOT NULL,
    byte_size INTEGER NOT NULL,
    page_count INTEGER,
    is_locker_item INTEGER NOT NULL DEFAULT 0,
    original_stored INTEGER NOT NULL DEFAULT 0,
    encrypted_blob_relpath TEXT,
    blob_nonce BLOB,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE UNIQUE INDEX idx_docs_unique_sha256
    ON documents(profile_id, sha256_hex)
    WHERE deleted_at IS NULL;
CREATE INDEX idx_docs_profile_acct_period
    ON documents(profile_id, account_id, period_start, period_end);

CREATE TABLE source_rows (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    page_num INTEGER NOT NULL,
    row_num INTEGER NOT NULL,
    raw_json TEXT NOT NULL,
    raw_date TEXT,
    raw_amount_paise INTEGER,
    raw_balance_paise INTEGER,
    row_fingerprint TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(document_id, page_num, row_num)
);

CREATE TRIGGER trg_source_rows_immutable
BEFORE UPDATE ON source_rows
BEGIN
    SELECT RAISE(ABORT, 'source_rows are immutable');
END;

CREATE TABLE transactions (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    account_id TEXT NOT NULL REFERENCES accounts(id),
    logical_txn_key TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    is_active INTEGER NOT NULL DEFAULT 1,
    superseded_by_id TEXT REFERENCES transactions(id),
    txn_date TEXT NOT NULL,
    description TEXT NOT NULL,
    amount_paise INTEGER NOT NULL,
    running_balance_paise INTEGER,
    category TEXT,
    reference_no TEXT,
    units_dec TEXT,
    price_dec TEXT,
    scheme_name TEXT,
    occurrence_ordinal INTEGER NOT NULL DEFAULT 1,
    record_kind TEXT NOT NULL CHECK (record_kind IN ('statement', 'entered_by_you', 'estimate', 'to_verify')),
    is_transfer_excluded INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    UNIQUE(logical_txn_key, version)
);

CREATE INDEX idx_txn_profile_acct_date
    ON transactions(profile_id, account_id, txn_date)
    WHERE is_active = 1;
CREATE INDEX idx_txn_match_lookup
    ON transactions(profile_id, abs(amount_paise), txn_date)
    WHERE is_active = 1;
CREATE INDEX idx_txn_category_date
    ON transactions(profile_id, category, txn_date)
    WHERE is_active = 1;

CREATE TABLE transaction_sources (
    transaction_id TEXT NOT NULL REFERENCES transactions(id),
    source_row_id TEXT NOT NULL REFERENCES source_rows(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    PRIMARY KEY (transaction_id, source_row_id)
);

CREATE TABLE rules (
    id TEXT PRIMARY KEY,
    profile_id TEXT REFERENCES profiles(id),
    rule_kind TEXT NOT NULL CHECK (rule_kind IN ('category', 'account_type', 'threshold')),
    priority INTEGER NOT NULL,
    condition_json TEXT NOT NULL,
    result_json TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    version INTEGER NOT NULL DEFAULT 1,
    is_builtin INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_rules_lookup ON rules(profile_id, rule_kind, enabled, priority);

CREATE TABLE audit_events (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    actor_profile_id TEXT NOT NULL REFERENCES profiles(id),
    undo_group_id TEXT NOT NULL,
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    before_json TEXT,
    after_json TEXT,
    undone_at TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_audit_profile_time ON audit_events(profile_id, created_at DESC);
CREATE INDEX idx_audit_undo_group ON audit_events(undo_group_id);

CREATE TRIGGER trg_audit_events_append_only
BEFORE UPDATE ON audit_events
WHEN NEW.action != OLD.action
  OR NEW.entity_type != OLD.entity_type
  OR NEW.entity_id != OLD.entity_id
  OR IFNULL(NEW.before_json, '') != IFNULL(OLD.before_json, '')
  OR IFNULL(NEW.after_json, '') != IFNULL(OLD.after_json, '')
BEGIN
    SELECT RAISE(ABORT, 'audit_events are append-only');
END;
"#;

const MIGRATION_V2_UP: &str = r#"
CREATE TABLE reminders (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    reminder_type TEXT NOT NULL,
    title TEXT NOT NULL,
    due_date TEXT NOT NULL,
    amount_paise INTEGER,
    recurrence TEXT,
    source_label TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'done', 'dismissed')),
    previous_status TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_reminders_profile_due ON reminders(profile_id, due_date);
"#;

const MIGRATION_V2_DOWN: &str = r#"
DROP TABLE IF EXISTS reminders;
"#;

const MIGRATION_V3_UP: &str = r#"
CREATE TABLE locker_items (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    title TEXT NOT NULL,
    doc_type TEXT NOT NULL,
    institution TEXT NOT NULL,
    linked_account_id TEXT,
    document_date TEXT NOT NULL,
    keywords TEXT NOT NULL,
    blob_filename TEXT NOT NULL,
    nonce BLOB NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_locker_profile ON locker_items(profile_id);

CREATE TABLE fd_records (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    fd_number TEXT,
    institution TEXT,
    principal_paise INTEGER,
    interest_rate_bps INTEGER,
    start_date TEXT,
    maturity_date TEXT,
    maturity_amount_paise INTEGER,
    interest_payout TEXT,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_fd_profile ON fd_records(profile_id);

CREATE TABLE interest_certificates (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    institution TEXT,
    financial_year TEXT,
    interest_paise INTEGER,
    tds_paise INTEGER,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_icert_profile ON interest_certificates(profile_id);

CREATE TABLE mutual_fund_entries (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    scheme_name TEXT NOT NULL,
    rta TEXT,
    entry_kind TEXT NOT NULL,
    txn_date TEXT,
    units_dec TEXT,
    nav_dec TEXT,
    cost_paise INTEGER,
    market_value_paise INTEGER,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_mf_profile ON mutual_fund_entries(profile_id);

CREATE TABLE share_entries (
    id TEXT PRIMARY KEY,
    profile_id TEXT NOT NULL REFERENCES profiles(id),
    document_id TEXT NOT NULL REFERENCES documents(id),
    symbol TEXT NOT NULL,
    entry_kind TEXT NOT NULL,
    trade_date TEXT,
    quantity_dec TEXT,
    price_dec TEXT,
    cost_paise INTEGER,
    current_value_paise INTEGER,
    reference_no TEXT,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_shares_profile ON share_entries(profile_id);
"#;

const MIGRATION_V3_DOWN: &str = r#"
DROP TABLE IF EXISTS share_entries;
DROP TABLE IF EXISTS mutual_fund_entries;
DROP TABLE IF EXISTS interest_certificates;
DROP TABLE IF EXISTS fd_records;
DROP TABLE IF EXISTS locker_items;
"#;

const MIGRATION_V4_UP: &str = r#"
CREATE TABLE IF NOT EXISTS vault_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
"#;

const MIGRATION_V4_DOWN: &str = r#"
DROP TABLE IF EXISTS vault_settings;
"#;

const MIGRATION_V1_DOWN: &str = r#"
DROP TRIGGER IF EXISTS trg_audit_events_append_only;
DROP TRIGGER IF EXISTS trg_source_rows_immutable;
DROP TABLE IF EXISTS audit_events;
DROP TABLE IF EXISTS rules;
DROP TABLE IF EXISTS transaction_sources;
DROP TABLE IF EXISTS transactions;
DROP TABLE IF EXISTS source_rows;
DROP TABLE IF EXISTS documents;
DROP TABLE IF EXISTS accounts;
DROP TABLE IF EXISTS consents;
DROP TABLE IF EXISTS profiles;
"#;
