# Test Scenarios (Synthetic Family + Edge Cases)

Covered by `./scripts/test-demo.sh`:
- Environment prerequisite checks (`check-environment.sh`)
- Family extraction parity (`demo_family_verification.rs`): SBI CSV, ICICI CSV, Axis CSV, multi-page SBI PDF, multi-sheet HDFC XLSX, FD receipt PDF (exact quarterly compounding), interest certificate PDF, CAMS CAS CSV, Zerodha tradebook CSV, profile isolation in SQLCipher
- Edge-case safety: corrupt/empty/scanned PDFs, malformed XLSX, unsupported extension, bad UTF-8 encoding
- All 74 Rust workspace tests (domain, security, storage, audit, extraction, ingest, reconciliation, golden/metamorphic, KPIs, Calendar, Money Story, Ask EN/HI, rules, family, Locker, mobile bridge, IPC, failure/recovery)
- Desktop frontend strict TypeScript & Vite build
- Static offline network & URL audit
