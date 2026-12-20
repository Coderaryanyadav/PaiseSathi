# Paisa Saathi — Database & Financial Data Design

> **Engine:** SQLite + SQLCipher (AES-256-CBC with HMAC-SHA512 per page, `PRAGMA foreign_keys = ON;`, `PRAGMA journal_mode = WAL;`)
> **Precision Rule:** All monetary amounts are **signed 64-bit integer paise** (`INTEGER`, `₹1.00 = 100`). Rates use basis points (`INTEGER`, `7.25% = 725`) or exact decimal strings (`TEXT`, validated via `rust_decimal::Decimal`). Units/NAVs use `TEXT` decimal strings. **No `REAL` / floating-point columns store money.**
> **Immutability Rule:** Raw extracted source records (`source_rows`) are **immutable**. User corrections and replacement statements create versioned rows (`transaction_versions` / `is_active` flags), never silently overwriting history.

## 1. Entity-Relationship Diagram

```mermaid
erDiagram
    PROFILES ||--o{ CONSENTS : "grants/receives"
    PROFILES ||--o{ DOCUMENTS : owns
    PROFILES ||--o{ ACCOUNTS : owns
    PROFILES ||--o{ REMINDERS : owns
    PROFILES ||--o{ RULES : configures
    PROFILES ||--o{ AUDIT_EVENTS : logs
    PROFILES ||--o{ SAVED_QUERIES : saves
    PROFILES ||--o{ CUSTOM_KPIS : defines

    ACCOUNTS ||--o{ DOCUMENTS : "linked to"
    ACCOUNTS ||--o{ TRANSACTIONS : holds
    ACCOUNTS ||--o{ HOLDINGS : tracks
    ACCOUNTS ||--o{ FD_RECORDS : details
    ACCOUNTS ||--o{ CERTIFICATES : summarizes

    DOCUMENTS ||--o{ SOURCE_ROWS : "contains (immutable)"
    SOURCE_ROWS ||--o{ TRANSACTION_SOURCES : proves
    TRANSACTIONS ||--o{ TRANSACTION_SOURCES : "traced from"

    DUPLICATE_GROUPS ||--o{ DUPLICATE_GROUP_MEMBERS : groups
    TRANSACTIONS ||--o{ DUPLICATE_GROUP_MEMBERS : member
    TRANSACTIONS ||--o{ MATCHES : "left/right"
    FD_RECORDS ||--o{ MATCHES : "left/right"
    ACCOUNTS ||--o{ MATCHES : "joint/merge"
```

## 2. Core Tables, Constraints & Indexes

### 2.1 `profiles` & `consents` (Ownership & Privacy)
- **`profiles`**: `id TEXT PK (UUIDv7)`, `display_name TEXT NOT NULL`, `pin_salt BLOB`, `pin_hash BLOB` (Argon2id, nullable if optional PIN disabled on profile switch), `recovery_key_hash BLOB`, `preferred_lang TEXT NOT NULL DEFAULT 'en'`, `view_mode TEXT NOT NULL DEFAULT 'simple'`, `created_at TEXT NOT NULL`, `archived_at TEXT`.
- **`consents`**: `id TEXT PK`, `owner_profile_id TEXT NOT NULL FK→profiles`, `grantee_profile_id TEXT NOT NULL FK→profiles`, `scope TEXT NOT NULL CHECK(scope IN ('view_combined','manage_assisted'))`, `granted_at TEXT NOT NULL`, `revoked_at TEXT`, `audit_event_id TEXT NOT NULL`.
  - **Constraint:** Partial unique index `(owner_profile_id, grantee_profile_id, scope) WHERE revoked_at IS NULL`.
  - **Ownership Rule:** Every financial table carries `profile_id NOT NULL FK→profiles`. Queries enforce `WHERE profile_id = ?` unconditionally.

### 2.2 `documents` & `upload_batches`
- **`upload_batches`**: `id TEXT PK`, `profile_id TEXT NOT NULL FK→profiles`, `status TEXT CHECK(status IN ('running','paused','completed','failed'))`, `total_files INT`, `done_files INT`, `checkpoint_json TEXT`, `created_at TEXT`, `updated_at TEXT`.
- **`documents`**: `id TEXT PK`, `profile_id TEXT NOT NULL FK→profiles`, `batch_id TEXT FK→upload_batches`, `account_id TEXT FK→accounts`, `original_filename TEXT NOT NULL`, `doc_kind TEXT NOT NULL` (`bank_stmt`, `fd_receipt`, `fd_interest_cert`, `mf_cas`, `broker_tradebook`, `broker_holdings`, `loan_stmt`, `card_stmt`, `insurance_policy`, `other_locker`), `institution TEXT`, `period_start TEXT`, `period_end TEXT`, `sha256_hex TEXT NOT NULL`, `byte_size INT NOT NULL`, `page_count INT`, `is_locker_item INT NOT NULL DEFAULT 0`, `original_stored INT NOT NULL DEFAULT 0`, `encrypted_blob_relpath TEXT`, `blob_nonce BLOB`, `blob_key_id TEXT`, `extracted_text_fts TEXT` (for offline Locker search), `status TEXT NOT NULL`, `created_at TEXT NOT NULL`, `deleted_at TEXT`.
  - **Unique constraint:** `UNIQUE(profile_id, sha256_hex) WHERE deleted_at IS NULL` (guarantees FR-57 exact-file dedup).
  - **Index:** `idx_docs_profile_acct_period (profile_id, account_id, period_start, period_end)`.

### 2.3 `accounts`
- `id TEXT PK`, `profile_id TEXT NOT NULL FK→profiles`, `institution TEXT NOT NULL`, `display_name TEXT NOT NULL`, `last4 TEXT CHECK(length(last4) <= 4)`, `account_type TEXT NOT NULL` (15 asset classes: `savings`, `current`, `fd`, `rd`, `post_office`, `bond`, `mutual_fund`, `shares`, `nps`, `gold`, `ppf_sukanya`, `epf`, `insurance`, `loan`, `credit_card`, `other`), `type_confirmed INT NOT NULL DEFAULT 0`, `currency TEXT NOT NULL DEFAULT 'INR'`, `latest_value_paise INT`, `latest_value_date TEXT`, `record_kind TEXT NOT NULL CHECK(record_kind IN ('statement','entered_by_you','estimate','to_verify'))`, `joint_group_id TEXT`, `merged_into_account_id TEXT FK→accounts`, `created_at TEXT NOT NULL`.
  - **Index:** `idx_accounts_profile_type (profile_id, account_type)`, `idx_accounts_inst_last4 (profile_id, institution, last4)`.
  - **Security:** Full account numbers are **never** stored (NFR-2).

### 2.4 `source_rows` (Immutable Provenance Layer)
- `id TEXT PK`, `profile_id TEXT NOT NULL`, `document_id TEXT NOT NULL FK→documents`, `page_num INT NOT NULL`, `row_num INT NOT NULL`, `raw_json TEXT NOT NULL`, `raw_date TEXT`, `raw_amount_paise INT`, `raw_balance_paise INT`, `row_fingerprint TEXT NOT NULL`, `created_at TEXT NOT NULL`.
  - **Unique constraint:** `UNIQUE(document_id, page_num, row_num)`.
  - **Immutability:** Trigger forbids `UPDATE` on `source_rows` (only `DELETE` allowed when owning document is explicitly deleted and archived/removed per FR-67).

### 2.5 `transactions` & `transaction_sources` (Versioned Ledger)
- **`transactions`**: `id TEXT PK`, `profile_id TEXT NOT NULL FK→profiles`, `account_id TEXT NOT NULL FK→accounts`, `logical_txn_key TEXT NOT NULL`, `version INT NOT NULL DEFAULT 1`, `is_active INT NOT NULL DEFAULT 1`, `superseded_by_id TEXT FK→transactions`, `txn_date TEXT NOT NULL` (`YYYY-MM-DD`), `description TEXT NOT NULL`, `amount_paise INT NOT NULL` (signed: credit > 0, debit < 0), `running_balance_paise INT`, `category TEXT`, `reference_no TEXT`, `units_dec TEXT`, `price_dec TEXT`, `scheme_name TEXT`, `occurrence_ordinal INT NOT NULL DEFAULT 1`, `record_kind TEXT NOT NULL CHECK(record_kind IN ('statement','entered_by_you','estimate','to_verify'))`, `is_transfer_excluded INT NOT NULL DEFAULT 0`, `created_at TEXT NOT NULL`.
  - **Unique constraint:** `UNIQUE(logical_txn_key, version)`.
  - **Indexes (SC-3, SC-4):**
    - `idx_txn_profile_acct_date (profile_id, account_id, txn_date) WHERE is_active = 1`
    - `idx_txn_match_lookup (profile_id, abs(amount_paise), txn_date) WHERE is_active = 1`
    - `idx_txn_category_date (profile_id, category, txn_date) WHERE is_active = 1`
- **`transaction_sources`** (Many-to-Many provenance): `transaction_id TEXT NOT NULL FK→transactions`, `source_row_id TEXT NOT NULL FK→source_rows`, `document_id TEXT NOT NULL FK→documents`, `PRIMARY KEY(transaction_id, source_row_id)`.
  - **Deletion behaviour (FR-55, FR-67):** Deleting a document deletes its `transaction_sources` rows and `source_rows`. Any `transactions` row that still has ≥1 remaining `transaction_sources` row (from an overlapping statement or another format) **survives unchanged**. Only orphaned rows with 0 remaining sources are removed (inside the same ACID transaction, logged to `audit_events` for undo).

### 2.6 `holdings`, `fd_records` & `certificates`
- **`holdings`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `account_id TEXT NOT NULL FK→accounts`, `holding_type TEXT` (`mutual_fund`, `shares`, `nps`, `gold`, `bond`, `ppf`, `epf`, `other`), `identifier TEXT` (ISIN/folio/ticker), `institution TEXT`, `name TEXT NOT NULL`, `invested_paise INT`, `current_value_paise INT`, `units_dec TEXT`, `nav_or_price_dec TEXT`, `as_of_date TEXT`, `record_kind TEXT NOT NULL`, `source_document_id TEXT FK→documents`, `is_active INT DEFAULT 1`.
  - **Dedup key:** `(profile_id, institution, identifier, holding_type)`.
- **`fd_records`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `account_id TEXT NOT NULL FK→accounts`, `fd_number_masked TEXT`, `institution TEXT NOT NULL`, `principal_paise INT NOT NULL`, `interest_rate_bps INT NOT NULL`, `compounding TEXT NOT NULL DEFAULT 'quarterly'`, `payout_mode TEXT NOT NULL`, `start_date TEXT NOT NULL`, `maturity_date TEXT NOT NULL`, `expected_maturity_paise INT`, `payout_account_id TEXT FK→accounts`, `status TEXT NOT NULL CHECK(status IN ('running','matured','renewed','closed'))`, `renewed_into_fd_id TEXT FK→fd_records`, `record_kind TEXT NOT NULL`, `source_document_id TEXT FK→documents`.
- **`certificates`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `account_id TEXT FK→accounts`, `institution TEXT NOT NULL`, `financial_year TEXT NOT NULL` (e.g. `2025-26`), `cert_type TEXT` (`fd_interest`, `bank_interest`, `tds`), `interest_paise INT NOT NULL`, `tds_paise INT NOT NULL DEFAULT 0`, `document_id TEXT FK→documents`.

### 2.7 `matches` & `duplicate_groups`
- **`duplicate_groups`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `canonical_entity_type TEXT`, `canonical_entity_id TEXT`, `reason TEXT NOT NULL`, `status TEXT CHECK(status IN ('auto_confirmed','pending_review','user_confirmed','user_rejected'))`, `created_at TEXT NOT NULL`.
- **`duplicate_group_members`**: `group_id TEXT FK→duplicate_groups`, `entity_id TEXT NOT NULL`, `document_id TEXT FK→documents`, `PRIMARY KEY(group_id, entity_id)`.
- **`matches`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `left_type TEXT NOT NULL`, `left_id TEXT NOT NULL`, `right_type TEXT NOT NULL`, `right_id TEXT NOT NULL`, `match_kind TEXT NOT NULL CHECK(match_kind IN ('own_transfer','fd_investment','fd_interest','fd_maturity','sip_mf','emi_loan','card_bill','same_fd','same_holding','joint_account','same_account'))`, `score_bps INT NOT NULL` (0–10000), `reason_json TEXT NOT NULL`, `status TEXT NOT NULL CHECK(status IN ('auto_matched','pending_user','confirmed','rejected'))`, `decided_by TEXT`, `created_at TEXT NOT NULL`.
  - **Unique constraint:** `UNIQUE(profile_id, left_type, left_id, right_type, right_id, match_kind)`.
  - Rejected matches are retained so future uploads never re-prompt the same rejected pair (`FR-63`).

### 2.8 `reminders`, `rules`, `saved_queries`, `custom_kpis` & `audit_events`
- **`reminders`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `account_id TEXT FK→accounts`, `reminder_type TEXT`, `title TEXT NOT NULL`, `due_date TEXT NOT NULL`, `amount_paise INT`, `recurrence TEXT`, `source_kind TEXT` (`document`/`entered_by_you`), `source_id TEXT`, `status TEXT CHECK(status IN ('open','done','dismissed'))`.
- **`rules`**: `id TEXT PK`, `profile_id TEXT`, `rule_kind TEXT` (`category`, `account_type`, `threshold`), `priority INT NOT NULL`, `condition_json TEXT NOT NULL`, `result_json TEXT NOT NULL`, `enabled INT NOT NULL DEFAULT 1`, `version INT NOT NULL DEFAULT 1`, `is_builtin INT NOT NULL DEFAULT 0`.
- **`saved_queries`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `lang TEXT NOT NULL`, `query_text TEXT NOT NULL`, `intent_json TEXT NOT NULL`, `created_at TEXT NOT NULL`.
- **`custom_kpis`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `name TEXT NOT NULL`, `definition_json TEXT NOT NULL`, `created_at TEXT NOT NULL`.
- **`audit_events`**: `id TEXT PK`, `profile_id TEXT NOT NULL`, `actor_profile_id TEXT NOT NULL`, `undo_group_id TEXT NOT NULL`, `action TEXT NOT NULL`, `entity_type TEXT NOT NULL`, `entity_id TEXT NOT NULL`, `before_json TEXT`, `after_json TEXT`, `undone_at TEXT`, `created_at TEXT NOT NULL`.
  - **Immutability:** Append-only (only `undone_at` may be set once).

## 3. Deletion, Retention & Recovery Behaviour
- **Account merge (`FR-65`):** Soft-redirects via `merged_into_account_id`; reversible via `audit_events`.
- **Single file delete (`FR-55`, `FR-67`):** Confirmation modal → single ACID transaction deletes only `transaction_sources` for that document and orphaned `transactions`/`source_rows`; overlapping shared transactions survive.
- **Full profile delete / wipe (`FR-56`):** Double confirmation → overwrites DB & Locker blobs cleanly (`secure_delete = ON` + file truncation/overwrite before unlink), logs zero financial details.
- **Crash recovery (`FR-70`):** WAL mode + single transaction per batch commit ensures a power cut leaves either the full batch committed or zero partial rows.
