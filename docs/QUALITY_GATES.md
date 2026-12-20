# Project Quality Gates (Phase 19)

| Gate | Requirement | Verification Command |
| --- | --- | --- |
| **G1. Compilation & Tests** | 0 errors, 0 failed tests | `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline` |
| **G2. Static Analysis** | 0 Clippy errors | `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo clippy --workspace --all-targets --offline` |
| **G3. Exact Money Math** | 0 `f32`/`f64` for currency; 0 paise discrepancy on golden tests | `ps-reconcile` & `ps-calc` tests |
| **G4. Frontend Type Safety** | Strict `tsc --noEmit` + Vite build clean | `npm --prefix apps/desktop run build` |
| **G5. Offline Zero-Cloud** | 0 banned network/telemetry crates; 0 external URLs; CSP `connect-src 'none'` | Static grep + runtime packet capture before release |
| **G6. Crypto & Isolation** | SQLCipher unreadable w/o key; Argon2id 64 MiB; Locker AAD; profile consent gate | `ps-security`, `ps-storage`, `ps-family`, `phase12_ipc_integration` |
| **G7. Release Packaging** | Signed `.dmg`/`.msi`/`.AppImage`, `.apk`/`.ipa`, `cargo audit`, KSC-1 5-senior pilot | Pre-release manual + device gates |
