# Desktop Production Release Checklist (Phase 15)

**Current Verdict:** **NOT YET PRODUCTION-READY** (core engine hardened & verified; native packaging, signing, and runtime verification remain open).

## Passed
- [x] Least-privilege Tauri 2 capabilities (`core:default` only) & strict CSP (`connect-src 'none'`)
- [x] Production Argon2id (`65_536 KiB, t=3, p=1`), envelope DEK, rate limiting, 15-min session TTL
- [x] SQLCipher encrypted DB, immutable `source_rows`, append-only `audit_events`
- [x] XLSX zip-bomb / path-traversal / XXE guard + PDF 25 MiB cap + in-memory parsing
- [x] Exact integer-paise math & quarterly FD compounding verified to 0 paise discrepancy
- [x] Static zero-network / zero-external-URL audit (`PASS`)
- [x] Optimized `--release` benchmarks (see `PERFORMANCE_BENCHMARKS.md`)

## Open Release Gates (Blocking Public Production Ship)
- [ ] Run `cargo tauri build` for macOS `.dmg`, Windows `.msi`, and Linux `.AppImage`/`.deb`
- [ ] Sign & notarize binaries and publish `SHA256SUMS`
- [ ] Test fresh install, upgrade, migration, uninstall, and crash recovery on each OS
- [ ] Execute runtime OS packet capture verifying 0 outbound packets on compiled binary
- [ ] Execute `cargo audit` CVE check
- [ ] Benchmark 100 real masked Indian bank/CAS PDFs (and peak RSS < 1.5 GB)
- [ ] Complete KSC-1 usability pilot with 5 senior citizens
