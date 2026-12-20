# Paisa Saathi — Phased Implementation Roadmap

> **Current Phase:** Phase 0 (Planning & Architecture — awaiting approval before Phase 1).
> **Gate Rule:** No phase begins until the previous phase passes its acceptance criteria, security checks, and completion report.

---

## Phase 0: Discovery, Architecture & Planning *(Current)*
- Read and catalogue all requirements from `Paisa Saathi - Requirements document FINAL.pdf`.
- Inventory available skills, tools, plugins, and local runtimes (`SKILLS_AND_TOOLS.md`).
- Design system architecture, database schema, security model (`docs/ARCHITECTURE.md`).
- Record ADRs & open ambiguities (`docs/ADRS.md`).
- Build full requirements traceability matrix (`docs/REQUIREMENTS_TRACEABILITY.md`).
- **Exit Gate:** User approves architecture, open-question defaults, and Phase 1a start.

---

## Phase 1a — Foundation & Core Laptop App (P0)
Split into verifiable sub-milestones so each piece is tested to the paisa before building the next:

### 1a.1 — Workspace, Domain, Crypto & Encrypted Storage
- Initialize Rust workspace (`ps-domain`, `ps-crypto`, `ps-storage`) + Tauri 2 + React/TS skeleton.
- `MoneyPaise` (`i64`), fixed-point rates/NAV, `RecordKind`, Indian formatting (`₹12,00,000`, `1 Apr 2025`).
- SQLCipher database, migrations, rollback strategy, Argon2id PIN lock, recovery key, SHA-256 fingerprinting.
- ACID batch writer, `audit_log` + undo framework, redacted structured logging.
- **Exit Gate:** Unit + integration tests prove paisa exactness, encryption at rest, profile scoping, atomic rollback, and undo.

### 1a.2 — Document Extraction & Deterministic Rules Engine
- `ps-extract`: CSV, XLS/XLSX, and digital PDF parsers (with password prompt support, damaged-file isolation, size/page limits).
- Indian bank layout adapters (single column, debit/credit, Dr/Cr, DMY, EN/HI headers).
- FD receipt, FD interest certificate, CAMS/KFintech CAS, and broker tradebook/holdings parsers.
- `ps-rules`: Built-in deterministic account-type and category rules (`packs/rules/*.json`).
- **Exit Gate:** Golden-fixture tests pass to the paisa on synthetic/masked bank, FD, MF, and broker documents; bad files never stop a batch.

### 1a.3 — Consolidation, Integrity & Financial Health Centre
- `ps-reconcile`: SHA-256 exact dedup, multiset overlap dedup, genuine repeat preservation, cross-account/instrument matching with scored thresholds, FD/holding dedup, same-account merge detection, paisa-exact balance continuity checks, replacement diff preview.
- Background multi-core ingestion queue with pause/resume & restart recovery (`SC-1`–`SC-5`).
- **Exit Gate:** Full BR-6 integrity test suite passes (double upload, renamed/re-formatted, overlapping period, twin ₹500 ATM withdrawals, SIP/EMI/card/FD interest single-counting, missing row detection).

### 1a.4 — Analytics, Calendar, Money Story & Offline Query Engine
- `ps-analytics`: All 12 predefined KPIs, My Money Today, Financial Calendar (30/60/90 days), reminder lifecycle, FD renewal detection, deterministic Monthly Money Story.
- `ps-lang` & `ps-query`: JSON language packs (`en.json`, `hi.json`), completeness validator, deterministic typed NL query parser, predefined one-tap queries, answer composition with provenance.
- **Exit Gate:** Hand-calculated KPI verification tests; EN & HI predefined + 20 custom query tests; Money Story matches monthly report figures exactly.

### 1a.5 — Senior-Citizen-First Desktop UI & Packaging
- Accessible design system (high contrast, ≥18px text, ≥48px primary buttons, Simple View default, Levels 1–3 progressive disclosure, permanent offline privacy badge).
- All 5 primary sections: Home (My Money Today), My Money, Calendar, Reports (incl. Health Centre), Settings.
- Guided bulk upload & exception-only review cards; side-by-side doubtful match resolver; source drill-down.
- Double-click packaging for macOS (and CI/build config for Windows/Linux).
- **Exit Gate:** Playwright/browser E2E tests, accessibility audit, network-silence test (`KSC-3`), performance benchmarks (`NFR-8`).

---

## Phase 1b — Family, Locker, Voice, Rules UI & More Languages (P1)
- Family profiles, explicit revocable consent, joint-account single-counting (`FR-45`–`FR-48`).
- Personal Financial Locker with AES-256-GCM encryption, PIN gate, linking, offline search (`FR-49`–`FR-51`).
- Offline voice questions & read-aloud answers with transcript confirmation (`FR-38`, benchmarked engine).
- Rules management screen with impact preview, history, undo, configurable thresholds (`FR-40`–`FR-44`, `SC-7`).
- PDF consolidation report export (`FR-23`), yearly/quarterly review (`FR-26`), custom KPIs (`FR-28`), saved custom queries (`FR-35`).
- Marathi (`mr.json`) and Gujarati (`gu.json`) language packs (`FR-39`).
- Archive older years to encrypted local file (`SC-6`).

---

## Later Release — Insights & Planning (P2)
- Quick cash/expense entry (`FR-9`).
- Unusual-activity & missing-expected-income flags (`FR-72`, `FR-73`).
- Retirement cash-flow planner with labelled estimates (`FR-74`).
- Family emergency summary as PIN-protected local PDF (`FR-75`).

---

## Phase 2 — Mobile App (P2)
- Android & iOS Tauri 2 apps reusing `crates/ps-*`, rules, and language packs unchanged (`FR-53`).
- Local encrypted device-to-device transfer (`FR-54`, zero cloud).
