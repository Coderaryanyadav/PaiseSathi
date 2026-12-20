# Phase 1a Release Gate Checklist

## Verified Complete (Automated / Measured)
- [x] Exact integer-paise math (`MoneyPaise(i64)`), zero floats in financial engine
- [x] Argon2id envelope keystore + one-time recovery key + PIN rotation + backoff
- [x] SQLCipher encrypted DB + versioned migrations + rollback
- [x] Immutable `source_rows` & append-only `audit_events` triggers
- [x] Modular offline extraction (`CSV`, `XLS/XLSX`, digital `PDF`, bank/FD/MF/shares, Hindi headers)
- [x] Batch error isolation, SHA-256 dedup, pause/resume
- [x] Occurrence-aware dedup preserving genuine repeated withdrawals (e.g., twin ₹500 ATM)
- [x] Cross-account transfer / SIP / EMI matching & single-counting
- [x] Balance continuity, FD interest/renewal checks, diff preview, source-preserving delete
- [x] All 12 predefined KPIs verified against independent hand calculations
- [x] Financial Calendar (30/60/90d + undo) & deterministic Monthly Money Story
- [x] Offline `Ask Paisa Saathi` (EN + HI, 9 predefined + 20 custom + prompt-injection safe)
- [x] 14-step end-to-end integration test (`phase6_e2e_journey.rs`)
- [x] Actual 200k-txn KPI/Story benchmark (**11 ms** vs 2,000 ms target)
- [x] Static zero-network / zero-external-URL audit (`PASS`)
- [x] Full workspace test suite (**46/46 PASS**) & UI build (**PASS**)

## Remaining Before Public Phase 1a Release (Honest Open Gates)
- [ ] Wire Tauri 2 native IPC bridge connecting `apps/desktop` directly to `ps-engine`
- [ ] Build & test signed double-click installers for **macOS (`.dmg`)**, **Windows (`.msi`)**, and **Linux (`.AppImage`/`.deb`)**
- [ ] Benchmark 100 real masked Indian bank/CAS PDFs (and peak RSS < 1.5 GB)
- [ ] Run runtime OS-level packet capture verifying 0 outbound packets during packaged app run
- [ ] Conduct KSC-1 usability pilot with **5 representative senior citizens** (15-min check)
