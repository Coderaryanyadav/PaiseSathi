# Installation & Distribution Guide (Phase 18)

> **Status:** No pre-built signed `.dmg`, `.msi`, `.AppImage`, `.apk`, `.aab`, or `.ipa` artifacts are attached yet.

- **Developers / Internal Testing:** Follow [BUILD_AND_INSTALLATION.md](./BUILD_AND_INSTALLATION.md) for offline Rust tests, `--release` benchmarks, and desktop UI build.
- **End-User Release Process:** Build via `cargo tauri build` (desktop) and `flutter build` + `ps-mobile-bridge` (mobile), sign & notarize per OS requirements, publish `SHA256SUMS`, and distribute manually (zero auto-updater network polling).
