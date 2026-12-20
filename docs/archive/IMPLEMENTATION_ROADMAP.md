# Paisa Saathi — Implementation Roadmap

> **Current Phase:** Phase 0 (Complete — awaiting user approval before starting Phase 1).
> **Rule:** Every milestone must pass unit, integration, golden-dataset, security, and regression tests before advancing.

---

## Phase 1a — Core Laptop Application (P0)

### Milestone 1a.1 — Workspace, Domain, Crypto & Encrypted Storage
- Initialize Rust workspace (`crates/ps-domain`, `ps-security`, `ps-storage`, `ps-audit`) + Tauri 2 + React/TS skeleton.
- Implement `MoneyPaise` (`i64`), fixed-point `Decimal` helpers, `AccountType` (15 classes), `RecordKind`, Indian currency/date formatters (`₹12,00,000`, `1 Apr 2025`).
- Implement envelope encryption (`Argon2id` + `AES-256-GCM` + `HKDF` + `zeroize` + one-time recovery key).
- Implement SQLCipher schema (all tables, triggers forbidding `source_rows` updates, unique constraints, indexes, migrations + rollback).
- Implement append-only `audit_events` + undo orchestration + redacted structured logger.
- **Exit Gate:** Tests verify paisa precision, DB unreadable without PIN, profile isolation, trigger immutability, atomic rollback, and undo.

### Milestone 1a.2 — Ingestion, Extraction, Normalization & Deterministic Rules
- Implement `ps-ingest` (limits, SHA-256 fingerprint, password prompt state, `rayon` multi-core worker pool, pause/resume checkpoints).
- Implement `ps-extract` + `ps-normalize`: CSV, XLS/XLSX (with zip-bomb protection), digital PDFs (incl. password-protected); bank-specific layout adapters (1-col, Dr/Cr, split, DMY, EN/HI headers); FD receipts & interest certs; CAMS/KFintech CAS; broker tradebooks/holdings.
- Implement `ps-rules` (`packs/rules/*.json` built-in account-type & category rules, strict determinism).
- Build synthetic masked **golden dataset** with independently hand-calculated expected JSON outputs.
- **Exit Gate:** Golden fixtures match to the paisa; corrupt/wrong-password/zip-bomb files isolate cleanly without aborting batch.

### Milestone 1a.3 — Deduplication, Reconciliation & Financial Health Centre
- Implement `ps-dedup`: exact SHA-256, cross-format matching, overlapping-period multiset matching, genuine repeat `occurrence_ordinal` preservation.
- Implement `ps-reconcile`: incremental candidate lookup (`SC-3`), scored cross-account/instrument matching (`FR-61`–`FR-63`), FD/holding dedup (`FR-64`), same-account merge detection (`FR-65`), paisa-exact balance continuity checks (`FR-66`), replacement statement diff preview (`FR-68`), FD renewal detection (`FR-32`).
- **Exit Gate:** Full BR-6 integrity suite passes (double upload, renamed/re-formatted, overlapping period, twin ₹500 ATM withdrawals, SIP/EMI/card/FD interest single-counting, missing row gap, diff preview, undo).

### Milestone 1a.4 — Calculations, Calendar, Money Story & Offline Query Engine
- Implement `ps-calc`: all 12 predefined KPIs (`FR-27`), Net Worth, My Money Today (`FR-24`), Financial Calendar 30/60/90 days (`FR-29`–`FR-31`), investment returns (`FR-18`), Monthly Money Story (`FR-25`).
- Implement `ps-lang` (`packs/lang/en.json`, `hi.json` + completeness validator) & `ps-query` (deterministic typed NL parser, Devanagari digit normalization, predefined one-tap queries, answer composer with provenance & period).
- **Exit Gate:** All 12 KPIs match hand calculations; Money Story equals monthly report; EN & HI predefined + 20 custom queries pass offline.

### Milestone 1a.5 — Senior-Citizen-First Desktop UI, Packaging & Verification
- Build accessible design system (bundled Noto Sans + Noto Sans Devanagari fonts, high contrast, ≥18px body, ≥48px main buttons, Simple View default, Levels 1–3 progressive disclosure, permanent offline privacy badge).
- Build 5 primary sections: Home (My Money Today), My Money, Calendar, Reports (incl. Health Centre), Settings.
- Guided bulk upload & exception-only review (`SC-5`); side-by-side doubtful match resolver (`FR-63`); source provenance drill-down (`FR-67`).
- Package double-click macOS `.dmg` (and Windows/Linux build configs).
- **Exit Gate:** Playwright/browser E2E + `axe-core` a11y audit, runtime network-silence verification (`KSC-3`), performance benchmarks (`NFR-8`), and dependency audit (`cargo audit`, `npm audit`).

---

## Phase 1b — Family, Locker, Voice, Rules UI & More Languages (P1)
- Family profiles, revocable consent, joint-account single-counting (`FR-45`–`FR-48`).
- Encrypted Personal Financial Locker, linking, offline search (`FR-49`–`FR-51`).
- Offline voice Q&A & read-aloud (`FR-38` — benchmark `whisper.cpp` vs `Vosk` first).
- Rules screen with impact preview, history/undo, configurable thresholds & limits (`FR-40`–`FR-44`, `SC-7`).
- PDF reports (`FR-23`), yearly/quarterly review (`FR-26`), custom KPIs (`FR-28`), saved custom queries (`FR-35`).
- Marathi (`mr.json`) & Gujarati (`gu.json`) language packs (`FR-39`).
- Archive older years to encrypted local file (`SC-6`).

## Later Release — Insights & Planning (P2)
- Quick cash entry (`FR-9`), unusual-activity & missing-income flags (`FR-72`, `FR-73`).
- Retirement cash-flow planner (`FR-74`), family emergency summary PIN-locked PDF (`FR-75`).

## Phase 2 — Mobile App (P2)
- Android & iOS apps reusing `crates/ps-*`, rules, and language packs unchanged (`FR-53`).
- Encrypted local device-to-device transfer (`FR-54`, zero cloud).
