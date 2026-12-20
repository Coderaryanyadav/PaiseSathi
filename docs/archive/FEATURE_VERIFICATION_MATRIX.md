# Independent Feature Verification Matrix

Classification legend:
`1` Fully implemented & verified · `2` Implemented, partially verified · `3` UI only · `4` Backend only · `5` Mock/hardcoded · `6` Broken · `7` Missing

| Area | Requirements | Classification | Honest Evidence / Gap |
| --- | --- | --- | --- |
| Domain & Exact Math | NFR-6, FR-71 | **1** | `ps-domain` verified (4 tests); zero floats for money |
| Encryption, Keystore, PIN, Recovery | NFR-2, KSC-3 | **4** | `ps-security` + `ps-engine` verified; desktop UI lock screen is **3 (UI only)** |
| Encrypted DB, Migrations, Triggers, Undo | FR-69, FR-70 | **1** | `ps-storage` verified (SQLCipher, rollback, triggers, isolation) |
| Document Extraction (CSV / digital PDF) | FR-1–FR-7 | **2** | Synthetic fixtures verified (9 tests); real masked bank PDFs pending |
| Spreadsheet Extraction (XLS/XLSX) | FR-1 | **2** | `calamine 0.40` compiles & rejects corrupt file; real workbook + zip-bomb guard pending |
| Scanned PDF OCR | Open Q #2 | **7** | Intentionally deferred (`ADR-003`) |
| Upload & Review UI | FR-4, UX-18 | **3** | `UploadReview.tsx` works visually in browser, not yet wired to `ps-ingest` IPC |
| Deduplication & Reconciliation | FR-14–FR-16, FR-57–FR-68 | **4** | `ps-reconcile` verified (12 adversarial tests); UI Health Centre pending |
| 12 Predefined KPIs & Money Story | FR-24–FR-27 | **4** | `ps-calc` verified against hand calculations; live UI binding pending |
| Financial Calendar & Undo | FR-29–FR-31 | **4** | `ps-calc` verified (30/60/90d + undo); live UI binding pending |
| Ask Paisa Saathi (typed EN/HI) | FR-33–FR-37 | **4** | `ps-query` verified (9 EN + 9 HI + 20 custom + DEF-002 fixed); UI Ask panel pending |
| Offline Voice STT/TTS | FR-38 | **4 (stub)** | State machine in `ps-query/src/voice.rs`; real audio models missing (**7**) |
| Configurable Rules, Preview, Undo | FR-40–FR-44 | **4** | `ps-rules/src/engine.rs` verified; Rules UI screen pending |
| Language Packs (`en`, `hi`, `mr`, `gu`) | FR-39 | **1 (data)** | Complete key parity verified across all 4 packs |
| Family Profiles, Consent & Joint Dedup | FR-45–FR-47 | **4** | `ps-family/src/family.rs` verified (6-profile cap, consent isolation, joint once) |
| Personal Financial Locker | FR-49–FR-51 | **4** | `ps-family/src/locker.rs` verified (AES-256-GCM, AAD, search, secure delete) |
| Local Encrypted Family/Mobile Transfer | FR-48, FR-54 | **1 (core)** | `DEF-001` fixed (production Argon2id); SHA-256 & profile checks verified |
| PDF Report Exporter | FR-23, FR-75 | **7** | Data model exists (`PeriodReport`), PDF rendering backend not implemented |
| Quick Cash, Unusual, Missing Income, Planner, Emergency Summary | FR-9, FR-72–FR-75 | **4** | `ps-calc/src/insights.rs` verified (3 tests) |
| Double-Click Desktop Installers (Win/macOS/Linux) | FR-52 | **7** | Tauri 2 bundle not yet built |
| Android / iOS Native App | FR-53 | **7** | `ps-mobile-bridge` ready (3 tests); native mobile UI shells not yet built |
| KSC-1 Usability Pilot (5 Seniors) | UX-10, KSC-1 | **7** | Requires packaged app + human participants |
