# Paisa Saathi — Product Improvement Report

> Updated: 2026-12-21  
> Scope: Real desktop app (`Paisa Saathi.app` / `Paisa-Saathi-0.1.0-arm64.dmg`), Tauri 2 IPC, Rust core (`crates/ps-*`), and React UI (`apps/desktop/src/`).

## Root-Cause Defect Discovered From Live macOS Screenshot
- **Symptom:** The real installed macOS desktop window displayed `"Browser Preview Mode: No native SQLCipher database is attached in a plain web browser."`
- **Root cause:** `apps/desktop/src-tauri/tauri.conf.json` did not set `"withGlobalTauri": true`. In Tauri 2, `window.__TAURI__` is not injected by default, so `apps/desktop/src/api.ts::getTauriInvoke()` returned `null` even inside the native WebView.
- **Fix applied:** Added `"withGlobalTauri": true` under `"app"` in `apps/desktop/src-tauri/tauri.conf.json` and rebuilt `dist-releases/Paisa-Saathi-0.1.0-arm64.dmg`.

## Senior-Citizen-First Improvements Applied
1. **Plain-language Indian English & Hindi copy:** Replaced stale `"in the next phase"` developer wording in `packs/lang/en.json` and `packs/lang/hi.json` with clear action-oriented guidance (keeping exact key parity across all 4 language packs).
2. **High Contrast Mode:** Added persistent `Standard` / `High Contrast` setting (`data-contrast="high"`) in `apps/desktop/src/styles.css` and `App.tsx`, meeting stronger border, ink, and focus contrast needs.
3. **Ask Paisa Saathi layout:** Fixed the input/button grid (`ps-ask-row`: `1fr auto`) so the question box is wide and easy to read on desktop and stacks cleanly on narrow screens. Added accessible `aria-label` to the question input.
4. **Prior verified fixes retained:** `#[tauri::command(rename_all = "snake_case")]` (`AUD-01`), server-side `require_authorized_profile()` (`AUD-02`), float-free `parseRupeesToPaise()` (`AUD-03`), SQLCipher migration v2 `reminders` + atomic `persist_document_bundle()` (`AUD-04`/`AUD-05`), and real `UploadReview.tsx` + `App.tsx` IPC hydration (`AUD-06`).

## Remaining Product Gaps
- Structured SQLCipher persistence for FD receipts, interest certificates, mutual fund CAS, and share tradebook line items.
- Automatic `last4` extraction during statement import (currently defaults to `"0000"`).
- UI screens for Family Profiles/Consent, Personal Financial Locker, Rules Editor, Add Account form, and Reminder Edit/Delete.
- Offline voice STT/TTS (`FR-38`), PDF report layout exporter (`FR-23`/`FR-75`), and scanned PDF OCR (`ADR-003`).
- Mobile C-ABI linking (`libps_mobile_bridge.so` / `.a`) into Android APK and iOS IPA.
