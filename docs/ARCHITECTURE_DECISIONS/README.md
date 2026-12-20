# Architecture Decision Records (ADRs)

Individual records for every critical architectural decision, trade-off, and open product ambiguity in Paisa Saathi.

| ADR | Title | Status |
| --- | --- | --- |
| [ADR-001](./ADR-001-cross-platform-stack.md) | Cross-Platform Stack (Tauri 2 + Rust Core + React/TS) | Proposed |
| [ADR-002](./ADR-002-exact-financial-precision.md) | Exact Financial Precision (`i64` Paise + `Decimal`) | Accepted (Baseline) |
| [ADR-003](./ADR-003-pdf-extraction-and-ocr-scope.md) | Digital PDF Extraction & Deferred Offline OCR | Open Product Decision |
| [ADR-004](./ADR-004-immutable-sources-and-versioned-corrections.md) | Immutable Source Records & Versioned Corrections | Accepted (Baseline) |
| [ADR-005](./ADR-005-locker-originals-default.md) | Storing Original Uploaded Statements in Locker | Open Product Decision |
| [ADR-006](./ADR-006-indian-fy-and-fd-interest-defaults.md) | Indian Financial Year & FD Interest Calculation Defaults | Open (Clarify Compounding) |
| [ADR-007](./ADR-007-joint-account-deduplication.md) | Joint Account Deduplication Across Consented Profiles | Proposed |
| [ADR-008](./ADR-008-offline-pin-and-recovery-key.md) | Offline Envelope Encryption, PIN & One-Time Recovery Key | Proposed |
| [ADR-009](./ADR-009-offline-ai-and-query-boundary.md) | Offline AI Boundary (Intent Parsing Only, Zero Financial Math) | Accepted (Baseline) |
| [ADR-010](./ADR-010-offline-speech-engine.md) | Offline Speech Recognition Engine (Phase 1b) | Open Product Decision |
| [ADR-011](./ADR-011-offline-packaging-and-updates.md) | Packaging & Manual Signed Updates (No Auto-Updater) | Proposed |
| [ADR-012](./ADR-012-database-engine.md) | SQLite + SQLCipher for Encrypted Local Storage | Proposed |
