# Security Remediation Log (Phase 21)

| ID | Severity | File | Root Cause | Fix Applied | Regression Test | Status |
| --- | --- | --- | --- | --- | --- | --- |
| **SEC-21-01** | **High** | `crates/ps-security/src/lib.rs`, `crates/ps-engine/src/lib.rs` | `unlock()` checked `failed_attempts >= 7` without timestamp — missing backoff at attempts 4–6 and causing permanent local DoS at 7+ | Added `locked_until_epoch_secs` timestamp; enforces exact 5s/15s/60s/300s timed backoff cleanly and expires naturally | `sec_21_01_rate_limit_enforces_timed_backoff_without_permanent_lockout` | **FIXED & TESTED** |
| **SEC-21-02** | **Medium** | `crates/ps-engine/src/ipc.rs` | In-memory `reminders` vec in `IpcService` is not yet persisted/scoped by `profile_id` in SQLCipher | Tracked for DB persistence migration when full multi-profile UI wiring lands | Open | **OPEN** |
| **SEC-21-03** | **Medium** | `Cargo.lock` / CI | `cargo-audit` / `cargo-deny` CVE scanning not yet executed | Run once advisory DB fetch is approved | Open | **OPEN** |
| **DEF-001** | **Critical** | `crates/ps-family/src/transfer.rs` | Test-speed Argon2id params in transfer | Fixed to production `65_536 KiB, t=3` | `local_encrypted_family_transfer_roundtrip_and_wrong_passphrase` | **FIXED & TESTED** |
| **DEF-005** | **Medium** | `crates/ps-extract/src/file_readers.rs` | XLSX zip-bomb/traversal/XXE | Enforced 25 MiB compressed, 100 MiB expanded, 50:1 ratio, 2,000 entries, path & DTD/ENTITY checks | `security_zip_bomb.rs` (4 tests) | **FIXED & TESTED** |
