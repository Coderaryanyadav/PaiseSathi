# Paisa Saathi — Phase 1a Release Notes (Engine & UI Foundation v0.1.0)

> **Build Date:** 2026-12-21
> **Honest Status:** All **P0 Rust core engine crates** are implemented, integrated, and passing **46/46 automated tests offline**. The **React/TypeScript accessible desktop UI** compiles cleanly. Native double-click desktop installers (Tauri 2 `.dmg`/`.msi`/`.AppImage`) and human senior-citizen usability validation (KSC-1) remain **pending** before public release.

## Included in v0.1.0
- **Core Domain & Exact Math (`ps-domain`):** Signed `i64` paise (`MoneyPaise`), float-free parsing, Indian currency (`₹12,00,000`) & date (`1 Apr 2025`) formatting, `last4` masking, 16 asset classes, `RecordKind` tagging.
- **Security (`ps-security`):** Argon2id envelope keystore (`64 MiB, t=3, p=1`), random 256-bit DEK (`zeroize`), one-time printable recovery key, PIN rotation, exponential backoff, AES-256-GCM Locker helper with AAD, SHA-256 content fingerprinting.
- **Encrypted Storage & Audit (`ps-storage`, `ps-audit`):** SQLCipher encrypted SQLite, WAL + `synchronous=FULL` + `secure_delete=ON`, versioned migrations + rollback, immutable `source_rows` trigger, append-only `audit_events` trigger, strict `ProfileId` isolation, undo framework.
- **Document Intelligence (`ps-extract`, `ps-ingest`):** CSV, XLS/XLSX (`calamine`), digital PDF (`lopdf`, password-ready, line-preserving), bank layouts (single/split/Dr-Cr/Hindi), FD receipts, FD interest certificates, CAMS/KFintech CAS, Zerodha tradebooks, batch limits, pause/resume, error isolation.
- **Financial Integrity (`ps-reconcile`):** SHA-256 exact dedup, cross-format & overlapping-period multiset matching, genuine repeat preservation (`occurrence_ordinal`), deterministic scored movement matching, balance continuity checks, FD consolidation/interest/renewal detection, diff preview, source-preserving deletion.
- **Core Experience (`ps-calc`):** All 12 predefined KPIs (estimate & transfer excluded), Financial Calendar (30/60/90d + undo), deterministic template-based Monthly Money Story, Financial Health Centre.
- **Ask Paisa Saathi (`ps-query`):** Offline deterministic EN/HI query engine, all 9 predefined one-tap questions, 20+ tested custom variations, 8-part verified answers, prompt-injection & SQL-injection immunity.
- **Accessible Desktop UI (`apps/desktop`):** Senior-friendly design system (high contrast, ≥18px text, ≥48px buttons, EN/HI, text size selector, Simple/Detailed View, permanent privacy badge, strict CSP `connect-src 'none'`, drag-and-drop Upload & Review card).

## Known Limitations
1. Tauri 2 native desktop IPC bridge and signed `.dmg`/`.msi`/`.AppImage` installers are not yet packaged.
2. Live `apps/desktop` screens currently show honest empty states (not yet bound to `ps-engine` IPC commands).
3. Scanned image PDF OCR is deferred (`ADR-003`).
4. Real masked bank/RTA/broker PDF statements have not yet been supplied or benchmarked.
5. Human usability pilot with 5 senior citizens (KSC-1) has not been executed yet.
