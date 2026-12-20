# Independent Cybersecurity Audit Report

## Findings Verified
- **SQLCipher DB Encryption:** Verified raw bytes on disk do NOT begin with `SQLite format 3\0`; wrong key fails immediately.
- **Envelope Keystore & Argon2id:** Production default `65_536 KiB, t=3, p=1` with `ZeroizeOnDrop` DEK and printable one-time recovery key. **DEF-001 fixed** in `ps-family/src/transfer.rs` (upgraded from test-speed params to production params).
- **PIN Rate Limiting:** **DEF-003 fixed** in `ps-engine::unlock` (now enforces `SecurityError::RateLimited` after repeated failures).
- **Locker Confidentiality:** Per-document HKDF subkey + AES-256-GCM + AAD (`profile_id|doc_id`). Plaintext absent from raw `.enc` blob; wrong key and cross-profile reads both fail authentication.
- **Immutable Audit & Source Integrity:** SQLite triggers block `UPDATE` on `source_rows` and tampering with `audit_events`.
- **Profile & Consent Isolation:** Non-consenting profiles strictly excluded from `build_combined_overview`; `require_access` blocks unauthorized reads; cross-profile transfer rejected (`ProfileMismatch`).
- **Prompt & SQL Injection:** All SQL queries parameterized; `ps-query` ignores injected instructions and returns verified `ps-calc` numbers (`₹2,35,000`).
- **Offline Static Audit:** `RUST_NETWORK_AUDIT=PASS` (0 HTTP/network/telemetry crates in `Cargo.lock`) · `UI_EXTERNAL_URL_AUDIT=PASS` (0 external URLs) · CSP `connect-src 'none'`.

## Open Security Items (Non-Blocking for Core Engine, Required Before Release)
1. **SEC-21-01 (HIGH — FIXED in Phase 21):** `unlock()` now enforces timed backoff (`locked_until_epoch_secs`) at attempts 4+ and expires naturally (no permanent local DoS). Verified by `sec_21_01_rate_limit_enforces_timed_backoff_without_permanent_lockout`.
2. **SEC-21-02 (MEDIUM — OPEN):** `IpcService` in-memory `reminders` vec must be persisted and scoped by `profile_id` in SQLCipher before multi-profile desktop launch.
3. **Runtime packet capture** (`lsof`/firewall) not yet run on a compiled desktop binary.
4. **`cargo audit` / `cargo deny`** CVE database scan not yet executed (tools not installed locally).
