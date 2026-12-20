# Paisa Saathi — Final Independent Engineering & Functionality Audit

> **Audit Date:** 2026-12-21
> **Verdict:** **CONDITIONAL PASS (Backend Core Engine) / NOT READY FOR END-USER RELEASE (Desktop IPC, Packaging, Mobile UI, Real PDFs & Human Usability Pending)**

## 1. Executive Summary (Unvarnished Truth)
- **What genuinely works and is proven:** All **12 pure-Rust core crates** compile cleanly offline and pass **56/56 automated tests** with exact integer-paise arithmetic (`MoneyPaise(i64)`), SQLCipher encryption, Argon2id envelope keystore, immutable `source_rows` & append-only `audit_events` triggers, occurrence-aware dedup, cross-account transfer single-counting, 12 KPIs, Financial Calendar, deterministic Monthly Money Story, offline EN/HI query engine, family consent/joint-account dedup, encrypted Locker, deterministic configurable rules, 4 complete language packs (`en`, `hi`, `mr`, `gu`), Phase 10 insights/planner/emergency summary, and `ps-mobile-bridge`.
- **What is NOT yet connected to end users:**
  1. `apps/desktop` is a **UI shell only** — not yet wired to `ps-engine` over Tauri 2 native IPC. Its lock screen checks `pinInput.trim().length >= 4` client-side instead of calling `ps-engine::unlock`.
  2. No signed double-click installers (`.dmg`, `.msi`, `.AppImage`) or mobile binaries (`.apk`/`.ipa`) have been compiled yet.
  3. No **real** masked Indian bank/CAS/broker PDF statements have been supplied or tested yet (all extraction tests use synthetic fixtures).
  4. Offline STT/TTS voice models (`whisper.cpp` / `Vosk`) and PDF layout renderer are not yet bundled.
  5. The **KSC-1 usability pilot with 5 senior citizens** has not been run yet.

## 2. Critical & High-Severity Defects Found and FIXED During This Audit
1. **DEF-001 (CRITICAL — FIXED):** `ps-family/src/transfer.rs` hardcoded weak test-speed Argon2id parameters (`8_192 KiB, t=1`) in `export_encrypted_bundle`. **Fixed** to production `65_536 KiB, t=3, p=1` with a separate `export_encrypted_bundle_with_kdf` helper for tests. Verified by test assertion.
2. **DEF-002 (HIGH — FIXED):** `ps-query/src/lib.rs` extracted `institution_hint` (e.g., `"sbi"`, `"hdfc"`) in `parse_question` but **ignored it** in `answer_question` for `BankBalance`, returning the combined balance of all banks! **Fixed** to filter strictly by matching bank/institution and return `MissingData` when no matching bank account exists. Verified by tests (`show sbi bank balance` → `₹50,000`; `hdfc balance` with only an HDFC FD → `MissingData`).
3. **DEF-003 (HIGH — FIXED):** `ps-engine::unlock` incremented `failed_attempts` but never enforced `backoff_seconds()`. **Fixed** to return `SecurityError::RateLimited` once threshold is exceeded.

*(See [KNOWN_DEFECTS.md](./KNOWN_DEFECTS.md) for all remaining open defects including UI-IPC wiring and XLSX zip-bomb guards.)*
