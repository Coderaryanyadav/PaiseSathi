# Architecture Decision Records (ADRs)

This document records major technical decisions and resolves or tracks ambiguities identified in `Paisa Saathi - Requirements document FINAL.pdf`.

---

## ADR-001: Cross-Platform Stack — Tauri 2 + Rust Core + React/TypeScript UI
- **Status:** Proposed (awaiting Phase 0 approval)
- **Context:** KSC-2 requires a laptop app first (Windows, macOS, Linux, double-click install) and Android/iOS second, reusing the same core engine, rules, and language packs (NFR-9). KSC-3 mandates strict offline operation and strong encryption. NFR-8 requires processing 20 statements in <1 minute and up to 200,000 transactions under 1.5 GB RAM.
- **Decision:** Build the entire financial engine, extraction pipeline, crypto, storage, rules, reconciliation, query engine, and language pack loader as pure Rust crates (`crates/ps-*`). Wrap with Tauri 2 and a React + TypeScript accessible frontend.
- **Alternatives Rejected:**
  - *Electron + Node.js:* Large installer/RAM footprint and no direct mobile reuse path for Android/iOS.
  - *Flutter/Dart:* Not installed locally; smaller mature ecosystem for high-speed offline PDF/XLSX extraction, SQLCipher, and Argon2id.
- **Consequences:** Single authoritative engine compiles natively to desktop and mobile; tiny bundle size; requires Rust + Node toolchains during development.

## ADR-002: Monetary Representation — Signed 64-bit Integer Paise (`i64`)
- **Status:** Accepted (Phase 0 baseline)
- **Context:** NFR-6 requires paisa-exact accuracy (`opening + money in − money out = closing, to the paisa`). Floating-point arithmetic introduces rounding drift.
- **Decision:** Represent all currency values internally and in SQLite as signed `i64` paise (`₹1.00 = 100`). Credits are positive, debits negative (or explicit direction enum with positive magnitude in storage views; normalized signed delta for sums). Rates use basis points (`i32`) or fixed-point `Decimal`; NAV/units use `Decimal`.
- **Consequences:** Zero rounding errors in sums, balances, and reconciliation. Display layer formats in Indian grouping (`₹12,00,000` or `₹12,00,000.50` when paise ≠ 0).

## ADR-003: Ambiguity — PDF Extraction Strategy for Indian Banks & Scanned PDFs
- **Status:** Open (needs user confirmation + masked samples — PDF Open Questions #1 & #2)
- **Ambiguity:** FR-1–FR-7 require reading PDF statements (including password-protected ones), FD receipts, interest certificates, CAMS/KFintech CAS, and broker tradebooks. Page 25 asks: *which banks/fund houses/brokers come first?* and *should scanned statements/photos be read in Phase 1?*
- **Proposed Solution:** Phase 1a targets **text-based (digital) PDFs**, CSV, and XLS/XLSX using pluggable layout adapters. Scanned PDFs/OCR are explicitly detected (empty text layer) and shown with a clear plain-language message rather than guessing unreadable text. Offline OCR (e.g. bundled Tesseract) is deferred unless the user confirms it is required for Phase 1.
- **Impact:** Product scope, bundle size, and Phase 1a performance targets.

## ADR-004: Ambiguity — Storing Original Uploaded Statements in Locker Automatically vs. On Request
- **Status:** Open (PDF Open Question #5)
- **Ambiguity:** FR-50 says "Uploaded statements can be kept here as originals for traceability", while page 25 notes that originals consume most of the 300 MB per-profile budget.
- **Proposed Solution:** Default to storing **extracted structured records + SHA-256 fingerprint + metadata** for all uploads, with an explicit toggle ("Also keep original file in Locker", default OFF or prompted per batch) so the user controls storage usage. If the user keeps the original, it is AES-256-GCM encrypted.
- **Impact:** Storage budget and UX during upload.

## ADR-005: Ambiguity — Indian Financial Year & Date Defaults
- **Status:** Proposed (Phase 0 baseline)
- **Ambiguity:** FR-20, FR-26, and KPIs refer to "financial year" and "quarter" alongside Indian date formatting (`1 Apr 2025`, NFR-5).
- **Proposed Solution:** Default to the Indian Financial Year (**1 Apr – 31 Mar**): Q1 Apr–Jun, Q2 Jul–Sep, Q3 Oct–Dec, Q4 Jan–Mar. Calendar year (Jan–Dec) is available as a separate period option.
- **Consequences:** All yearly interest/TDS summaries and FD tax-year checks align with Indian banking practice.

## ADR-006: Ambiguity — FD Interest Expected Calculation (Simple vs. Compounding)
- **Status:** Open (needs clarification if exact bank compounding varies)
- **Ambiguity:** FR-16 checks "FD interest received against what the rate should give, and flag interest that is too low, too high or missing." It does not specify compounding frequency (simple, quarterly compounding, cumulative vs. non-cumulative payout).
- **Proposed Solution:** Store optional `payout_mode` (`monthly`, `quarterly`, `half_yearly`, `yearly`, `at_maturity`) and `compounding` (default `quarterly`, matching standard Indian bank FDs). For non-cumulative FDs, compute periodic simple/discounted payout; for cumulative FDs, compute quarterly compounded maturity value. Apply configurable `interest_tolerance_pct` (FR-41, default ±2% or ₹100 minimum band) so minor day-count (Actual/365 vs 366) differences do not create false alarms.
- **Impact:** Reduces false positives in the Financial Health Centre.

## ADR-007: Ambiguity — Joint Account Deduplication Across Family Profiles
- **Status:** Proposed (Phase 0 baseline)
- **Ambiguity:** FR-46 requires that a joint account held in two profiles is counted once in the combined family overview, while FR-45 keeps profiles completely separate without consent.
- **Proposed Solution:** Only when **both** profiles have granted consent to join the combined family view, detect matching `(institution, last4, account_type)` pairs across consented profiles and propose a `joint_account` match (never auto-merged silently). Once confirmed, both profiles keep their individual views, and the combined family view counts the account once with both owners labelled.
- **Impact:** Preserves strict privacy (NFR-11) and single-counting (BR-6).

## ADR-008: Ambiguity — Offline PIN Recovery vs. True Encryption Security
- **Status:** Proposed (Phase 0 baseline)
- **Ambiguity:** KSC-3 / NFR-2 mandate encryption and PIN lock with zero cloud. Without a server, there is no "forgot PIN email reset."
- **Proposed Solution:** Provide an optional printable/savable **one-time recovery key** created when the user sets a PIN. Without the PIN or recovery key, encrypted data cannot be decrypted (never store a backdoor). Communicate this plainly during PIN setup (UX-6).
- **Impact:** Critical security vs. usability safeguard for senior citizens.

## ADR-009: Ambiguity — Corrected/Replacement Statement Period Semantics
- **Status:** Proposed (Phase 0 baseline)
- **Ambiguity:** FR-68 states "a corrected or newer statement replaces its period only after the user sees the rows to be added, removed and changed."
- **Proposed Solution:** When an upload overlaps an existing statement from the same account and contains rows that conflict (same date/balance context, altered amount/description), mark it as a **candidate correction** instead of silently merging. Present a diff card (Added / Removed / Changed rows) with one-tap "Apply correction" / "Keep existing". Old rows remain in the audit log for undo (FR-69).
- **Impact:** Guarantees no silent overwrites (UX-17, FR-68).

## ADR-010: Ambiguity — Offline Speech-to-Text Engine (Phase 1b)
- **Status:** Open (PDF Open Question #4)
- **Ambiguity:** FR-38 requires offline voice recognition for English and Hindi (and later Marathi/Gujarati) with <5s response time.
- **Proposed Solution:** Defer engine selection to Phase 1b spike benchmarking `whisper.cpp` (tiny/base multilingual quantized) vs `Vosk` offline models for Hindi accuracy, RAM usage, and downloadable/bundled pack size. Phase 1a ships typed English/Hindi queries only (matching Delivery Priorities table on p. 24).
