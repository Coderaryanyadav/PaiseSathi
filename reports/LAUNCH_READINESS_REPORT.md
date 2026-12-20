# Paisa Saathi — Launch Readiness Report

> Updated: 2026-12-21  
> Honest verdict: **INTERNAL TESTING READY**

## Evidence Summary
- **Rust workspace tests (offline):** `74 passed, 0 failed, 0 ignored`
- **Desktop production build (`tsc --noEmit && vite build`):** PASS (`434ms`, `248.35 kB` JS / `76.62 kB` gzip)
- **Native macOS `.dmg`:** Rebuilt with `"withGlobalTauri": true` enabled so the native Tauri 2 WebView connects directly to Argon2id + SQLCipher (replacing the false `"Browser Preview Mode"` fallback shown in the earlier screenshot).
- **Static offline security:** Zero network/telemetry crates in root `Cargo.lock`; CSP enforces `connect-src 'none'`.
- **Android `.apk` & iOS unsigned `.ipa`:** Built in `dist-releases/` (Rust C-ABI mobile bridge not yet linked into the mobile binaries; iOS `.ipa` requires Apple Developer codesigning for physical devices).
- **Windows `.exe`:** Blocked on macOS; automated via `.github/workflows/release-installers.yml` on `windows-latest`.

## Why Verdict Is `INTERNAL TESTING READY` (Not Yet Senior-Citizen Pilot / Launch Ready)
1. Live click-through verification inside the rebuilt native `Paisa Saathi.app` (first-run setup → PIN unlock → CSV/PDF/XLSX import → restart persistence) must be confirmed on-device after installing the rebuilt `.dmg`.
2. Non-bank line-item persistence (FD, interest certificate, mutual fund, share tradebook) is not yet stored in SQLCipher tables.
3. Family/Locker/Rules UIs and Add Account / Edit-Delete Reminder forms are not yet built.
4. No signed/notarized macOS `.dmg`, Windows `.exe`, Rust-linked Android `.apk`, or signed iOS `.ipa` exist yet.
5. No moderated usability test with real senior citizens (KSC-1) has been run yet.
