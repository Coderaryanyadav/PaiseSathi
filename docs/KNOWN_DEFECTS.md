# Known Defects & Audit Remediation Log

| ID | Severity | Status | Affected Req | Root Cause | Remediation / Recommended Fix | Verification Test |
| --- | --- | --- | --- | --- | --- | --- |
| DEF-001 | **Critical** | **FIXED** | FR-48, FR-54, NFR-2 | `ps-family/src/transfer.rs` hardcoded test-speed Argon2id (`8_192 KiB, t=1`) | Switched default `export_encrypted_bundle` to production `ARGON2_M_COST_KIB` (`65_536 KiB, t=3`); added `*_with_kdf` for fast tests | `local_encrypted_family_transfer_roundtrip_and_wrong_passphrase` |
| DEF-002 | **High** | **FIXED** | FR-36, FR-37 | `ps-query::answer_question` ignored parsed `institution_hint` for `BankBalance` | Filtered bank accounts by hint; returns `MissingData` when no matching bank account exists | `twenty_custom_queries_and_edge_cases` (`sbi` → `₹50,000`, `hdfc` → `MissingData`) |
| DEF-003 | **High** | **FIXED** | NFR-2 | `ps-engine::unlock` tracked `failed_attempts` without enforcing lockout backoff | Returns `SecurityError::RateLimited` when lockout threshold reached | Code inspection + `cargo test --workspace --offline` |
| DEF-004 | **High** | **PARTIAL (Scaffolded)** | FR-52, NFR-2 | Client-side mock lock removed; `apps/desktop/src/api.ts` + `src-tauri/` Tauri 2 IPC host created | Run `cargo tauri build` after fetching Tauri 2 crates to produce signed `.dmg`/`.msi`/`.AppImage` installers | `npm run build` + browser lock refusal verified |
| DEF-005 | **Medium** | **FIXED** | NFR-7 | `ps-extract/src/file_readers.rs` had no XLSX zip-bomb guard | Added `validate_xlsx_zip_bounds` (100 MB expanded cap, 50:1 compression ratio) before `calamine` | `def005_rejects_xlsx_zip_bomb_ratio`, `def005_allows_normal_small_xlsx_zip` |
| DEF-006 | **Medium** | **FIXED** | FR-16 | `ps-reconcile/src/fd_reconcile.rs` computed simple interest only | Added `CompoundingMode::Quarterly` + exact `Decimal` `expected_fd_interest` | `def006_quarterly_compounding_matches_hand_calculation_to_paisa` (`₹8,243.22`) |
| DEF-007 | **Low** | **OPEN** | — | Harmless Cargo unused-dependency warnings in workspace manifests | Clean up unused `[dependencies]` entries when Tauri IPC wiring completes | `cargo test --workspace --offline` |
