# Test Execution Report (Live Run)

- **Command:** `./scripts/test-demo.sh`
- **Rust workspace tests:** **74 passed, 0 failed, 0 ignored** (includes new `demo_family_verification` against real generated PDFs, XLSXs, CSVs, and edge cases).
- **Desktop frontend build:** **PASS** (`tsc --noEmit && vite build`, **282 ms**).
- **Offline static security audits:** **PASS** (0 network/telemetry crates in `Cargo.lock`, 0 external URLs in desktop frontend).
- **Unsupported / Blocked (Honest):**
  - `[NOT IMPLEMENTED]` Offline Voice STT/TTS binaries (`FR-38`, `ADR-010`)
  - `[NOT IMPLEMENTED]` Local PDF report layout renderer (`FR-23`, `FR-75`)
  - `[NOT IMPLEMENTED]` Scanned PDF OCR (`ADR-003`)
  - `[BLOCKED]` Signed desktop installers (`.dmg`/`.msi`/`.AppImage`) & mobile (`.apk`/`.ipa`)
  - `[BLOCKED]` Real masked Indian bank PDF corpus & KSC-1 5-senior usability pilot
