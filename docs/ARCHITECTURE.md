# Paisa Saathi — System Architecture

> **Source of Truth:** `Paisa Saathi - Requirements document FINAL.pdf`
> **Status:** Phase 0 Baseline — awaiting user approval before Phase 1.

## 1. Architectural Goals & Non-Negotiable Boundaries
- **100% offline, zero cloud, zero telemetry (KSC-3, NFR-1–3).**
- **Single portable core engine** reusable unchanged across **Windows, macOS, Linux (Phase 1)** and **Android, iOS (Phase 2)** (KSC-2, NFR-9).
- **Exact financial arithmetic** — signed integer paise (`i64`) and fixed-point decimals (`Decimal`); zero IEEE-754 floating-point math for money (NFR-6).
- **Immutable source records & versioned corrections** — original extracted rows are never mutated silently; corrections create new versions linked via audit trail and diff preview (FR-67–FR-69).
- **Deterministic truth** — AI never computes financial figures, balances, dates, or explanations. Local AI (optional/Phase 1b+) is strictly sandboxed to natural-language intent/slot parsing.

## 2. Clean 15-Layer Module Separation

| # | Layer | Crate / Module | Responsibility | Forbidden Dependencies |
| --- | --- | --- | --- | --- |
| 1 | Financial domain engine | `ps-domain` | `MoneyPaise`, `Decimal`, `RecordKind`, `AccountType` (15 classes), `Provenance`, domain invariants | UI, DB, IO, AI, network |
| 2 | Document ingestion | `ps-ingest` | Batch queue, limits (size/pages/count), SHA-256 fingerprint, password prompt state, pause/resume checkpoint, multi-core worker pool | UI, calc, AI |
| 3 | Financial data extraction | `ps-extract` | Bank-specific & document-specific parsers (CSV, XLS/XLSX, digital PDF, FD receipts, certs, CAMS/KFintech CAS, broker tradebooks) with golden fixtures | DB writes, calc, UI |
| 4 | Transaction normalization | `ps-normalize` | Map extracted raw rows → canonical `RawTxn`, Indian DMY dates, Dr/Cr & single/split amounts, EN/HI headers, masked `last4`, preserve raw provenance | Calc, UI |
| 5 | Duplicate detection | `ps-dedup` | Exact file SHA-256, cross-format row match, overlapping-period multiset matching, genuine repeat `occurrence_ordinal` preservation | UI, AI |
| 6 | Reconciliation engine | `ps-reconcile` | Cross-account transfer linking, scored candidate pairs, FD/holding dedup, same-account merge detection, paisa-exact balance continuity checks, replacement diffs | UI, AI |
| 7 | Financial calculations | `ps-calc` | All 12 predefined + custom KPIs, Net Worth, My Money Today, Calendar, FD renewals, investment returns, Monthly Money Story data model,FY/CY rollups | UI, AI, raw parsers |
| 8 | Configurable rules | `ps-rules` | Deterministic category, account-type word rules, thresholds, rule impact preview, versioning, undo, restore defaults | UI, AI |
| 9 | Query interpretation | `ps-query` | Deterministic offline NL parser (dates, periods, accounts, banks, categories, amounts, payees), predefined queries, answer composer with provenance | Direct DB writes, float math |
| 10 | Offline AI integration | `ps-ai` | Optional local-only adapter trait for NL intent fallback / STT (whisper.cpp/Vosk in Phase 1b+). **Never** returns financial figures | Financial math, network |
| 11 | Language packs | `ps-lang` + `packs/lang/` | JSON packs (`en`, `hi` in 1a; `mr`, `gu` in 1b): UI strings, lexicons, answer & Money Story templates, completeness validator | Hardcoded UI logic |
| 12 | Database & storage | `ps-storage` | SQLCipher schema, versioned migrations, immutable source records, versioned corrections, ACID batch commit, derived cache invalidation | UI, network |
| 13 | Encryption & security | `ps-security` | Argon2id PIN KDF, recovery key, AES-256-GCM Locker crypto, `zeroize`, CSP policy, input validation, redacted structured logger | UI, network |
| 14 | Audit trail | `ps-audit` | Append-only audit events (`before`/`after` JSON, actor profile, `undo_group_id`), deterministic undo/redo orchestration | Silent mutations |
| 15 | UI presentation | `apps/desktop` (+ future `apps/mobile`) | Senior-citizen-first Simple View (default) / Detailed View, Levels 1–3 progressive disclosure, typed IPC only | Financial math, raw SQL |

## 3. High-Level System Architecture Diagram

```mermaid
flowchart TB
    subgraph UI["Layer 15: Presentation (Zero Financial Math)"]
        D["Desktop Shell: Tauri 2 (Win / macOS / Linux)<br/>React + TypeScript Accessible UI"]
        M["Future Mobile Shell: Tauri 2 (Android / iOS)"]
    end

    subgraph IPC["Typed Local IPC Boundary (CSP: connect-src 'none')"]
        F["ps-engine Facade"]
    end

    subgraph CORE["Shared Offline Core Engine (Pure Rust, Zero Network Crates)"]
        ING["2. ps-ingest"] --> EXT["3. ps-extract"] --> NORM["4. ps-normalize"] --> DED["5. ps-dedup"] --> REC["6. ps-reconcile"]
        RULES["8. ps-rules"]
        CALC["7. ps-calc"]
        QRY["9. ps-query"]
        AI["10. ps-ai (Optional Local Adapter)"]
        LANG["11. ps-lang + JSON Packs"]
        AUD["14. ps-audit"]
        DOM["1. ps-domain (MoneyPaise / Decimal)"]
        STOR["12. ps-storage (SQLCipher)"]
        SEC["13. ps-security (Argon2id / AES-GCM)"]
    end

    D --> F
    M -.->|"Phase 2 reuse"| F
    F --> ING
    F --> CALC
    F --> QRY
    F --> RULES
    F --> AUD
    NORM --> RULES
    REC --> STOR
    DED --> STOR
    CALC --> STOR
    CALC --> LANG
    QRY --> LANG
    QRY --> CALC
    QRY -.->|"Intent only (never figures)"| AI
    STOR --> SEC
    AUD --> STOR
    ING --> SEC
```

## 4. Module Dependency Diagram (Strict Acyclic Graph)

```mermaid
flowchart BT
    DOM["ps-domain"]
    SEC["ps-security"]
    LANG["ps-lang"]
    RULES["ps-rules"] --> DOM
    EXT["ps-extract"] --> DOM
    EXT --> SEC
    NORM["ps-normalize"] --> DOM
    NORM --> RULES
    DED["ps-dedup"] --> DOM
    DED --> SEC
    STOR["ps-storage"] --> DOM
    STOR --> SEC
    AUD["ps-audit"] --> STOR
    AUD --> DOM
    REC["ps-reconcile"] --> DOM
    REC --> RULES
    REC --> STOR
    REC --> AUD
    ING["ps-ingest"] --> EXT
    ING --> NORM
    ING --> DED
    ING --> REC
    ING --> STOR
    ING --> SEC
    CALC["ps-calc"] --> DOM
    CALC --> STOR
    CALC --> RULES
    CALC --> LANG
    AI["ps-ai (trait)"] --> DOM
    QRY["ps-query"] --> DOM
    QRY --> LANG
    QRY --> CALC
    QRY --> AI
    ENG["ps-engine"] --> ING
    ENG --> CALC
    ENG --> QRY
    ENG --> RULES
    ENG --> AUD
    UI["apps/desktop UI"] --> ENG
```

## 5. Key Data Flows
1. **Statement Ingestion:** `File` → size/page limit check → SHA-256 fingerprint check (`FR-57`) → isolated per-file parse (password prompt if needed, `FR-3`) → normalize (`DMY`, `MoneyPaise`, masked `last4`) → rule guesses marked unconfirmed → review card (grouped/exceptions at scale, `SC-5`) → dedup & reconciliation preview → **single ACID SQLite transaction** writing immutable source rows, provenance links, matches, health checks, and audit event (`FR-70`).
2. **Correction / Replacement Statement:** Overlap detected with conflicting rows → **diff preview** (`Added / Removed / Changed`, `FR-68`) → user confirms → old version marked superseded (`is_active = 0`, `superseded_by_version`), new version inserted → audit event enables one-tap undo (`FR-69`).
3. **Query Answering:** User types (1a) or speaks (1b) question → `ps-lang` + `ps-query` deterministic intent/slot extraction (optional `ps-ai` fallback for phrasing only) → `ps-calc` fetches verified figures with provenance → `ps-lang` formats concise answer, period, "as of", breakdown, and source links (`FR-37`).
4. **Profile Isolation:** Every `ps-storage` call accepts a mandatory, typed `ProfileId`. Combined family views verify active `consents` rows on every read (`NFR-11`, `FR-47`).

## 6. Performance & Capacity Architecture
- **Background multi-core parsing (`SC-1`):** `rayon` worker pool parses independent files concurrently while reporting per-file progress and ETA over IPC.
- **Pause/resume (`SC-2`):** `upload_batches` stores completed file SHA-256 checkpoints; restarting skips already-committed files.
- **Incremental reconciliation (`SC-3`):** Candidate pairs queried strictly inside `(profile_id, abs(amount_paise), txn_date BETWEEN d - window AND d + window)`.
- **Derived cache (`SC-4`):** `derived_cache` stores KPI/story/calendar snapshots keyed by `(profile_id, cache_key)`, invalidated only for touched accounts/periods.
- **Memory ceiling (`NFR-8`):** Streaming CSV/XLSX rows and sequential per-page PDF text extraction keep peak RAM well below 1.5 GB.
