# Paisa Saathi — Complete Functionality & End-to-End Wiring Audit

> Audit date: 2026-12-21  
> Host: macOS `Darwin arm64` (`rustc 1.100.1`, `node v26.15.0`, `openssl@3`)  
> Method: Direct source-code inspection, IPC contract tracing, offline Rust tests, Clippy, TypeScript strict build, and release compile. No claims based on earlier docs or screenshots.

---

## A. Executive Summary

- **Overall verdict:** **PARTIALLY FUNCTIONAL**
- **What genuinely works (verified by live tests):**
  - 14-crate pure-Rust offline engine (`crates/ps-*`) with zero network/telemetry crates.
  - SQLCipher AES-256 encrypted storage with versioned migrations (now v2, adding persistent `reminders`), immutable `source_rows` trigger, append-only `audit_events` trigger, foreign keys, `WAL`, `synchronous=FULL`, and `secure_delete=ON`.
  - Argon2id (`65_536 KiB, t=3, p=1`) envelope keystore, timed rate-limit backoff, session expiry, and server-side `profile_id` authorization checks in `IpcService`.
  - Real offline document extraction (`CSV`, digital `PDF`, `XLSX` with ZIP-bomb/XXE guards) and atomic persistence of bank statements (`documents`, `source_rows`, `transactions`, `transaction_sources`, `audit_events`) plus restart-persistent SHA-256 duplicate detection.
  - Deterministic KPIs, Money Story, FD quarterly compounding/TDS math, occurrence-aware duplicate/reconciliation logic, typed EN/HI Ask Paisa Saathi queries, and EN/HI/MR/GU language packs.
  - Desktop React/TypeScript frontend (`apps/desktop/src/`) now wired to typed IPC commands in `api.ts` (including exact float-free INR parsing, first-run vault setup, real PIN unlock, Settings save/undo, UploadReview import, Ask Paisa Saathi, My Money accounts/transactions, Calendar reminders, and Reports Money Story).
- **What is incomplete / blocked:**
  - `cargo-tauri` CLI is not installed locally, so live WebView GUI click-through E2E testing in a native desktop window has **not** yet been executed.
  - Structured SQLCipher persistence for FD receipts, interest certificates, mutual fund CAS, and share tradebook line items is not yet implemented inside `ingest_files()` (document metadata is stored and an explicit warning is returned).
  - Auto-created accounts during import currently use `last4 = "0000"` and match on `institution + account_type`, which can collide if a user has two accounts at the same bank of the same type.
  - No signed `.dmg`, `.exe`, `.apk`, or `.ipa` binaries built locally yet (automated in `.github/workflows/release-installers.yml`).
  - Offline voice STT/TTS (`FR-38`), local PDF report layout exporter (`FR-23`/`FR-75`), scanned PDF OCR (`ADR-003`), real masked Indian bank PDF corpus, and KSC-1 5-senior usability pilot remain unimplemented/pending.
- **Suitable for real users yet?** **No.** Suitable for controlled developer/synthetic-data testing once built with `cargo-tauri`.

---

## B. Feature Matrix

| Feature | UI | Backend | IPC | Database | E2E | Status |
|---|---|---|---|---|---|---|
| First-run setup & Argon2id vault | `App.tsx` | `PaisaEngine` | `engine_init_first_run` | `keystore.json` + SQLCipher `profiles` | Rust IPC tested | PARTIALLY WORKING (WebView untested) |
| PIN unlock / lock / rate limit | `App.tsx` | `PaisaEngine` | `engine_unlock`, `engine_lock` | `keystore.json` backoff | Rust IPC tested | PARTIALLY WORKING (WebView untested) |
| Profile preferences & Undo | `App.tsx` | `PaisaEngine` + `ps-audit` | `profile_update_prefs`, `profile_undo_prefs` | `profiles` + `audit_events` | Rust IPC tested | PARTIALLY WORKING (WebView untested) |
| Bank statement import (CSV/PDF/XLSX) | `UploadReview.tsx` | `ps-ingest` + `ps-extract` | `ingest_files` | `documents`, `source_rows`, `transactions`, `transaction_sources` | Rust IPC + `family_demo_001` tested | PARTIALLY WORKING (WebView untested) |
| Duplicate file detection (SHA-256) | `UploadReview.tsx` | `ps-ingest` | `ingest_files` | `documents` unique index | Rust IPC tested (restart-safe) | PARTIALLY WORKING |
| FD / Interest Cert / MF / Share line-item import | `UploadReview.tsx` | `ps-extract` parses | `ingest_files` | Metadata only (warning emitted) | Extract tested; DB partial | PARTIALLY WORKING |
| Accounts & Transactions view | `App.tsx` (`my_money`) | `EncryptedStore` | `account_list`, `transaction_list`, `account_create` | `accounts`, `transactions` | Rust IPC tested | PARTIALLY WORKING (no Add Account form yet) |
| Dashboard KPIs & Net Worth | `App.tsx` (`home`) | `ps-calc` | `snapshot_get` | Reads `accounts`, `transactions`, `reminders` | Rust tested | PARTIALLY WORKING (no transfer-link persistence yet) |
| Monthly Money Story | `App.tsx` (`reports`) | `ps-calc` | `snapshot_get` | Reads real KPIs | Rust tested | PARTIALLY WORKING |
| Ask Paisa Saathi (typed EN/HI) | `App.tsx` (`home`) | `ps-query` | `query_ask` | Reads `accounts`, `transactions`, `reminders` | Rust tested | PARTIALLY WORKING |
| Calendar & Reminders | `App.tsx` (`calendar`) | `ps-storage` | `reminder_list`, `reminder_add`, `reminder_toggle_done` | SQLCipher `reminders` (v2) | Rust IPC tested | PARTIALLY WORKING (no delete/edit UI yet) |
| Rules engine & preview | None yet | `ps-rules` | `rules_list`, `rules_preview` | Built-in defaults | Rust tested | DISCONNECTED (UI missing) |
| Family profiles & consent | None yet | `ps-family` | Not exposed in `main.rs` | `consents` table exists | Rust tested | DISCONNECTED (IPC & UI missing) |
| Personal Financial Locker | None yet | `ps-family::locker` | `locker_search` only | Encrypted blob dir | Rust tested | DISCONNECTED (upload/UI missing) |
| Offline Voice STT/TTS (`FR-38`) | None | None | None | None | None | NOT IMPLEMENTED |
| Local PDF report exporter (`FR-23`/`FR-75`) | None | None | None | None | None | NOT IMPLEMENTED |
| Scanned PDF OCR (`ADR-003`) | None | None | None | None | None | NOT IMPLEMENTED |
| Desktop/Mobile Installers (`.dmg`/`.exe`/`.apk`/`.ipa`) | Scaffolded | Ready | Ready | Ready | Blocked locally | NOT TESTABLE (needs `cargo-tauri`/CI) |

---

## C. End-to-End Wiring Map

1. **First-Run / Unlock:** `App.tsx` (`useEffect` → `getEngineStatus()`, form submit → `initFirstRun()` / `unlockEngine()`) → `api.ts` → `main.rs` (`engine_status`, `engine_init_first_run`, `engine_unlock`) → `IpcService` → `PaisaEngine` → `keystore.json` + SQLCipher `paisa_saathi.db`.
2. **Document Import:** `UploadReview.tsx` (`runImport()` reads `Uint8Array`) → `api.ts::ingestFiles()` → `main.rs::ingest_files` → `IpcService::ingest_files()` → `IngestionBatch` (`ps-ingest`/`ps-extract`) → `EncryptedStore::persist_document_bundle()` → SQLCipher `documents` + `source_rows` + `transactions` + `transaction_sources` + `audit_events` → `onImported()` refreshes dashboard.
3. **KPIs & Money Story:** `App.tsx::hydrateFromDb()` → `api.ts::getSnapshot()` → `main.rs::snapshot_get` (`rename_all = "snake_case"`) → `IpcService::get_snapshot()` → loads real `accounts`, `transactions`, `reminders` from SQLCipher → `ps_calc::compute_predefined_kpis()` + `build_monthly_money_story()` → rendered in `home` and `reports`.
4. **Ask Paisa Saathi:** `App.tsx::handleAsk()` → `api.ts::askQuestion()` → `main.rs::query_ask` → `IpcService::ask_question()` → real SQLCipher data → `ps_query::answer_question()` → verified direct answer + period + as-of date + coverage note.
5. **Reminders:** `App.tsx::handleAddReminder()` (float-free `parseRupeesToPaise()`) / toggle button → `api.ts` → `main.rs` (`reminder_add`, `reminder_list`, `reminder_toggle_done`) → SQLCipher `reminders` table (migration v2) + `audit_events`.
6. **Settings & Undo:** `App.tsx::handleSavePrefs()` / `handleUndoPrefs()` → `api.ts` → `main.rs` (`profile_update_prefs`, `profile_undo_prefs`) → `PaisaEngine` → SQLCipher `profiles` + `audit_events`.

---

## D. Defects Found & Fixed in This Audit

| ID | Severity | Module | Root Cause | Fix Applied | Regression / Verification |
|---|---|---|---|---|---|
| `AUD-01` | **P0/P1** | `apps/desktop/src-tauri/src/main.rs` | Tauri 2 defaults `#[tauri::command]` args to `camelCase`, while `api.ts` sends `snake_case` (`profile_id`, `undo_group_id`, `reminder_id`, `period_label`) — would fail at runtime inside Tauri WebView. | Added `#[tauri::command(rename_all = "snake_case")]` on all 7 multi-word-arg commands. | Verified arg parity across `api.ts` ↔ `main.rs`. |
| `AUD-02` | **P1** | `crates/ps-engine/src/ipc.rs` | Profile-scoped IPC methods accepted caller-supplied `profile_id` without verifying it matched the active unlocked session (`UNAUTHORIZED_PROFILE` gap). | Added `require_authorized_profile()` check on `update_preferences`, `undo_preferences`, `create_account`, `list_accounts`, `list_transactions`, `list_reminders`, `search_locker` (and indirectly `get_snapshot`, `ask_question`). | Added assertions in `phase12_ipc_integration.rs` verifying `UNAUTHORIZED_PROFILE` is returned. |
| `AUD-03` | **P1** | `apps/desktop/src/App.tsx` + `api.ts` | `handleAddReminder` used floating-point `Math.round(Number(remAmount) * 100)` violating `AGENTS.md` exact currency math rule. | Added string-based float-free `parseRupeesToPaise()` in `api.ts` and replaced `App.tsx` conversion. | Verified via `tsc --noEmit && vite build`. |
| `AUD-04` | **P1** | `crates/ps-engine/src/ipc.rs` | `ingest_files()` previously parsed in memory without saving to SQLCipher; then after persistence was added, non-bank documents (FD/MF/Share/Interest Cert) returned `status: "imported"` with `saved_txn_count: 0` without explaining why. | Wired full atomic SQLCipher persistence for bank transactions + persisted SHA-256 dedup; added explicit warning when `doc_kind != BankStatement`. | `phase12_ipc_integration.rs` & `phase23_failure_and_recovery.rs` pass. |
| `AUD-05` | **P1** | `crates/ps-storage/` + `ipc.rs` | `reminders` were stored in an in-memory `Vec` and lost on restart; `get_snapshot()`/`ask_question()` passed `period_txns: &[]`. | Added SQLCipher migration v2 (`reminders` table), `list_transactions()`, `list_document_fingerprints()`, `persist_document_bundle()`, and wired real DB reads into `get_snapshot()` & `ask_question()`. | 74/74 Rust workspace tests pass. |
| `AUD-06` | **P1** | `apps/desktop/src/UploadReview.tsx` & `App.tsx` | `UploadReview.tsx` guessed account types client-side without calling Rust; `App.tsx` never hydrated from SQLCipher and missed `api.ts` commands. | Rewrote `UploadReview.tsx` and `App.tsx` to call real typed IPC commands with zero fake data. | `npm --prefix apps/desktop run build` passes (`276ms`). |
| `AUD-07` | **P2** | `apps/desktop/src/App.tsx` & `api.ts` | `toggleReminderDone` lacked `try/catch`; `handleAddReminder` silently returned on missing title/date; `previewRules` was missing from `api.ts`. | Added `try/catch`, explicit validation notices, and exported `previewRules`. | `tsc --noEmit && vite build` passes. |

---

## E. Test & Build Results (Live Command Output)

Command: `./scripts/build.sh` (exit code `0`)

- **Rust workspace tests (offline):** `cargo test --workspace --offline --quiet` → **74 passed, 0 failed, 0 ignored**
- **Rust Clippy (offline):** `cargo clippy --workspace --all-targets --offline` → **exit 0** (pre-existing minor style/unused-dep warnings only; zero new warnings)
- **Desktop TypeScript & Vite production build:** `npm --prefix apps/desktop run build` → **PASS** (`276ms`, `246.74 kB` JS / `76.23 kB` gzip, `6.69 kB` CSS / `1.85 kB` gzip)
- **Rust `--release` build (offline):** `cargo build --workspace --release --offline` → **PASS** (`1.10s`)
- **Static web snapshot:** `dist-releases/paisa-saathi-desktop-web-dist.zip` (`SHA-256: 206ef23f92657c397f0bea4e383baf82ed6007374c79e31824d4120a211a0ea3`)
- **Native installers:** `BLOCKED` locally (`cargo-tauri` CLI not installed, Windows needs `windows-latest`, Android/iOS scaffolds not generated locally). Automated in `.github/workflows/release-installers.yml`.

---

## F. Financial Accuracy (Independent Verification)

Synthetic household `test-environment/families/family_demo_001/` verified against `test-environment/expected-results.json` by `crates/ps-engine/tests/demo_family_verification.rs` (**PASS**):

- **Bank closing balance:** `₹11,10,450.00`
- **External income:** `₹12,25,150.00`
- **External expense:** `₹4,59,700.00`
- **Internal transfers (excluded from income/expense):** `₹1,20,000.00`
- **Consolidated net worth:** `₹10,12,150.00`
- **FD quarterly compounding:** Verified to the exact paisa (`def006_quarterly_compounding_matches_hand_calculation_to_paisa`).

---

## G. Remaining Gaps (Unverified / Open)

1. Live native Tauri WebView click-through E2E test (`cargo-tauri` not installed locally).
2. Structured SQLCipher tables & persistence for FD receipts, interest certificates, mutual funds, and share tradebooks (currently bank transactions only; metadata stored for others with explicit warning).
3. Account `last4` detection during import (currently defaults to `"0000"` and deduplicates on `institution + account_type`).
4. Cross-account transfer reconciliation persistence inside `ingest_files()`.
5. UI screens for Family Profiles/Consent, Personal Financial Locker, Rules Editor, Add Account form, and Reminder Edit/Delete.
6. Offline voice STT/TTS (`FR-38`), local PDF report exporter (`FR-23`/`FR-75`), scanned PDF OCR (`ADR-003`), real masked Indian bank PDFs, runtime OS packet capture, and KSC-1 5-senior usability pilot.

---

## H. Final Readiness Verdict

**PARTIALLY FUNCTIONAL**

The encrypted Rust core, financial math, IPC security checks, and React/TypeScript wiring are real, tested, and honest. It is **not** ready for public end-users until the native Tauri WebView E2E pass, structured non-bank import persistence, family/locker/rules UIs, and signed installers are completed and verified.
