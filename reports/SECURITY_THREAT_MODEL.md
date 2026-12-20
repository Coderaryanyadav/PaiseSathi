# Paisa Saathi — Security Threat Model

> Updated: 2026-12-21  
> Architecture: 100% offline desktop (Tauri 2 + SQLCipher + pure-Rust crates) with strict CSP (`connect-src 'none'`).

| Threat | Mitigation Implemented | Verification Status |
|---|---|---|
| Local database theft / offline file read | SQLCipher AES-256 with random 256-bit DEK; raw file verified unreadable as plaintext SQLite | Verified (`ps-storage` tests) |
| PIN brute-force | Argon2id (`65_536 KiB, t=3, p=1`) envelope keystore + persistent timed backoff (`locked_until_epoch_secs`) | Verified (`phase21_security_regression.rs`) |
| Unauthorized cross-profile IPC access | Server-side `require_authorized_profile()` in `IpcService` rejects mismatched `profile_id` with `UNAUTHORIZED_PROFILE` | Verified (`phase12_ipc_integration.rs`) |
| Session lingering after inactivity | 15-minute `session_ttl` drops DEK and closes SQLCipher handle; `lock()` zeroizes key (`ZeroizeOnDrop`) | Verified (`phase12_ipc_integration.rs`) |
| Malicious XLSX / ZIP bomb / XXE | `validate_xlsx_zip_bounds()` enforces 25 MiB compressed, 100 MiB expanded, 50:1 ratio, 2,000 entries, path traversal & `<!DOCTYPE`/`<!ENTITY` rejection | Verified (`security_zip_bomb.rs`) |
| Path traversal in uploaded filename | `IpcService::validate_basename()` rejects `/`, `\`, and `..` | Verified (`phase12_ipc_integration.rs`) |
| SQL injection | 100% parameterized `rusqlite` queries; 0 `format!()` SQL statements in `crates/*/src/` | Verified (static scan) |
| Unexpected cloud / telemetry leakage | 0 network/telemetry crates in root `Cargo.lock`; Tauri CSP enforces `connect-src 'none'` | Verified (static scan; runtime OS packet capture still pending) |
| Tampered encrypted backups | AEAD authentication tag rejects modified ciphertext | Verified (`phase23_failure_and_recovery.rs`) |
| Supply-chain / dependency CVEs | Offline lockfiles verified; `cargo-audit` / `cargo-deny` not yet installed locally | **Pending** |
| Unsigned installer warning / tampering | macOS `.dmg` is ad-hoc unsigned; iOS `.ipa` is unsigned | **Pending** (requires signing certs) |
