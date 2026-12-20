# ADR-001: Cross-Platform Stack — Tauri 2 + Rust Core + React/TypeScript
- **Status:** Proposed (awaiting Phase 0 approval)
- **Context:** KSC-2 requires Windows, macOS, and Linux double-click installers first, and Android/iOS second, reusing the core engine, rules, and language packs unchanged (NFR-9). Both `rustc 1.100.1`, `node v26.15.0`, and `flutter/dart` are installed locally.
- **Decision:** Build the entire 14-layer core engine in pure Rust crates (`crates/ps-*`) with zero UI dependencies. Present it via **Tauri 2 + React/TypeScript**.
- **Alternative Considered:** Flutter/Dart (installed locally) is a strong UI option, but pairing Rust via FFI for PDF/XLSX/SQLCipher/Argon2id adds complexity on desktop compared to Tauri 2's native Rust IPC. Because the core is pure Rust, Flutter remains possible for Phase 2 mobile if desired.
- **Consequences:** Small installers (~10–25 MB), strict CSP (`connect-src 'none'`), native multi-core parsing, 100% engine reuse across desktop and mobile.
