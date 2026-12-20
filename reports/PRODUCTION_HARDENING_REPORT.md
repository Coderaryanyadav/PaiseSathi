# Paisa Saathi — Production Hardening Report

> Updated: 2026-12-21  
> Honest verdict: **INTERNAL TESTING READY**

## 1. Real Production Boundary
Paisa Saathi is an **offline-first personal & family financial record-keeping companion**. It does **not** connect to bank APIs, initiate payments/transfers, call cloud AI services, or send telemetry. Every imported figure is labelled as statement/record-backed (`statement` / `entered_by_you` / `estimate` / `to_verify`), never as a live bank-confirmed balance.

## 2. Static Safety & Security Scan (`crates/*/src/`)
- `f32` / `f64` usage: **0**
- String-formatted SQL (`format!("SELECT/INSERT/UPDATE/DELETE")`): **0**
- `unsafe` Rust blocks: **0**
- `panic!`, `todo!`, `unimplemented!` in `src/`: **0**
- Hardcoded API keys/secrets/passwords: **0**
- Network/telemetry crates in root `Cargo.lock`: **0**

## 3. Defects Fixed in This Pass
1. **P0 Locker restart data loss (`crates/ps-family/src/locker.rs`):** `FinancialLocker::open()` previously initialized an empty `items` list and never persisted its index, making stored encrypted documents invisible after restart. Added atomic write+rename `locker_index.json` persistence on `store_document()` and `secure_delete()`. *(Note: file contents are AES-256-GCM encrypted; `locker_index.json` metadata is currently stored on disk as plaintext JSON and should be moved into SQLCipher before public launch.)*
2. **P1 Rules restart loss (`crates/ps-engine/src/ipc.rs`):** Custom rules previously lived only in memory. Added atomic write+rename `custom_rules.json` persistence across `save_rule()`, `undo_rules()`, and `restore_builtin_rules()`.
3. **P1 Ownership check gap in `record_manual_cash_entry()` (`crates/ps-engine/src/ipc.rs`):** Explicit `account_id` is now verified against the authorized active profile's accounts (`UNAUTHORIZED_ACCOUNT` error if missing/foreign).
4. **Account `last4` collision during import (`crates/ps-engine/src/ipc.rs`):** Auto-created accounts previously hardcoded `last4 = "0000"` and matched only on `(institution, account_type)`. Added `extract_last4_hint()` (ignoring 4-digit calendar years `1990..=2099`) and updated matching to `(institution, account_type, last4)`.
5. **All 4 language packs wired (`apps/desktop/src/i18n.ts`, `App.tsx`):** Exposed `en`, `hi`, `mr`, and `gu` (all passing key-parity tests in `ps-lang`).
6. **Strict release gate (`scripts/build.sh`):** Removed `|| warn` on `run.sh check` so prerequisite failures are never silently swallowed.
7. **Prior session fixes verified:** `"withGlobalTauri": true` in `tauri.conf.json`, `#[tauri::command(rename_all = "snake_case")]`, server-side `require_authorized_profile()`, float-free `parseRupeesToPaise()`, SQLCipher migration v2 (`reminders`), atomic `persist_document_bundle()`, and persistent SHA-256 duplicate detection.

## 4. Live Verification Results
- `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline --quiet` → **75 passed, 0 failed, 0 ignored** (incl. `locker_rules_manual_cash_and_family_persist_across_restart`)
- `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo clippy --workspace --all-targets --offline` → **exit 0** (pre-existing minor style/unused-dep warnings only)
- `npm --prefix apps/desktop run build` → **PASS** (`tsc --noEmit && vite build`, `452ms`, `273.83 kB` JS / `82.44 kB` gzip)
- Rebuilt macOS `.dmg` → `dist-releases/Paisa-Saathi-0.1.0-arm64.dmg` (`14.13 MiB` app bundle, `SHA-256: bd59ad8c00fc3285b7a8adf5fb9c2a1c179982ee18950de386e2f4760ede5cec`)

## 5. Remaining External / Product Blockers Before Production Release
1. Live click-through verification inside the rebuilt native `Paisa Saathi.app` (first-run setup → import → restart persistence).
2. Structured SQLCipher persistence for FD receipts, interest certificates, mutual fund CAS, and share tradebooks.
3. Family Profiles/Consent, Personal Financial Locker, Rules Editor, Add Account, and Reminder Edit/Delete UIs.
4. Apple Developer signing/notarization for macOS `.dmg`, Windows `.exe` (via `.github/workflows/release-installers.yml` on `windows-latest`), Rust C-ABI linking into Android `.apk` / iOS `.ipa`, and iOS device codesigning.
5. Offline voice STT/TTS (`FR-38`), local PDF report exporter (`FR-23`/`FR-75`), scanned PDF OCR (`ADR-003`), real masked Indian bank PDF corpus, and moderated KSC-1 usability sessions with 5 senior citizens.
