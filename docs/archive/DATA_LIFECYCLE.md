# Data Lifecycle & Deletion Honesty (Phase 24)

| Data Type | Storage Location | Encryption | Deletion Behaviour | Residual Caveat |
| --- | --- | --- | --- | --- |
| Financial ledger & profiles | `paisa_saathi.db` | SQLCipher AES-256 | `PRAGMA secure_delete = ON` zeroes freed SQLite pages | Pre-existing user-exported backups remain untouched until user deletes them |
| Immutable source rows | `source_rows` table | SQLCipher AES-256 | Removed only when owning document is deleted (`FR-67`) | Shared transactions backed by ≥1 other file survive |
| Audit trail | `audit_events` table | SQLCipher AES-256 | Append-only (tampering blocked by SQLite trigger) | Cleared only on full profile/DB wipe |
| Locker documents | `locker/<uuid>.enc` | AES-256-GCM + HKDF + AAD | Overwritten with zeroes (`zeroize`) then unlinked | OS/SSD wear-leveling may retain old flash blocks |
| Uploaded statement bytes | RAM only during parse | In-memory | Dropped after parse (zero `/tmp/` files) | None written to disk unless user saves to Locker |
| Secrets / DEK | RAM only (`ZeroizeOnDrop`) | Argon2id-wrapped on disk | Zeroized on lock / drop | — |
