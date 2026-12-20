# Technical Debt Register (Phase 22)

| ID | Area | Debt Item | Priority | Target |
| --- | --- | --- | --- | --- |
| TD-01 | `ps-engine/src/ipc.rs` | Persist `reminders` and `seen_fingerprints` inside SQLCipher scoped by `profile_id` (`SEC-21-02`) | High | Next desktop integration milestone |
| TD-02 | `apps/desktop/src/` | Render live `api.ts` data in My Money, Calendar, Money Story, Ask, Rules, Family, Locker views | High | Next UI milestone |
| TD-03 | `apps/desktop/src-tauri` | Run `cargo tauri build`, sign & notarize `.dmg` / `.msi` / `.AppImage` | High | Desktop release milestone |
| TD-04 | `apps/mobile` | Cross-compile `ps-mobile-bridge` & bind Android Keystore / iOS Keychain / biometrics | High | Mobile milestone |
| TD-05 | `ps-extract` | Benchmark real masked Indian bank/RTA/broker PDFs; plug in `pdfium` if needed | High | Extraction certification |
| TD-06 | `ps-query` / `ps-calc` | Bundle offline STT/TTS voice models (`ADR-010`) & local PDF report renderer | Medium | Phase 1b completion |
| TD-07 | Tooling | Install/run `cargo-audit`, `cargo-deny`, Playwright + `axe-core` | Medium | CI hardening |
