# Release Blockers & Honest Recommendation (Phase 17)

## Release Recommendation
**HOLD PUBLIC RELEASE** — The core Rust financial, integrity, security, query, rules, family, Locker, and mobile-bridge engine is **strong and verified offline**, but the following real-world release blockers remain open:

| Blocker | Severity | Owner / Next Action |
| --- | --- | --- |
| Signed desktop installers (`.dmg`, `.msi`, `.AppImage`/`.deb`) not yet built | **High** | Fetch Tauri 2 crates, run `cargo tauri build`, sign & notarize |
| Native Android (`.apk`/`.aab`) & iOS (`.ipa`) apps not yet built | **High** | Cross-compile `ps-mobile-bridge`, run `flutter build`, bind Keystore/Keychain |
| Real masked Indian bank/CAS/broker PDF corpus not yet tested | **High** | Supply masked samples; benchmark 100 PDFs & peak RSS < 1.5 GB |
| KSC-1 usability pilot (5 senior citizens, <15 min, no Level 3) not run | **High** | Run pilot once desktop installer is built |
| Runtime OS packet capture & `cargo audit` CVE scan not yet executed | **Medium** | Run against compiled desktop binary before public distribution |
| Offline STT/TTS voice models (`ADR-010`) & PDF report renderer pending | **Medium** | Benchmark `whisper.cpp` vs `Vosk`; integrate local PDF writer |
