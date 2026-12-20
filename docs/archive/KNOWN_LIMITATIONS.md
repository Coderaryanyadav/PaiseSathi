# Known Limitations (Phase 18)

1. Native desktop installers (`.dmg`, `.msi`, `.AppImage`/`.deb`) and signed mobile binaries (`.apk`/`.aab`/`.ipa`) have not yet been compiled.
2. Live React UI screens still need final binding from `api.ts` hooks into full dashboard/family/locker/rules views.
3. No real masked Indian bank/RTA/broker PDF or XLSX statements have been tested yet (synthetic corpus only).
4. Scanned image-only PDF OCR is intentionally deferred (`ADR-003`).
5. Offline STT/TTS voice binary models (`whisper.cpp`/`Vosk`) and PDF layout renderer are not yet bundled.
6. KSC-1 usability pilot with 5 senior citizens has not yet been executed.
7. Runtime OS packet capture and `cargo audit` CVE scan are still pending.
