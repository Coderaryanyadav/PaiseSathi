# Reproducible Build & Installation Instructions (Phase 15)

## 1. Local Engine Verification (Works Fully Offline After Initial Fetch)
```bash
# Run all automated Rust workspace tests offline (macOS Homebrew OpenSSL 3)
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline

# Run optimized release-mode benchmarks
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --release -p ps-engine --test phase6_e2e_journey --offline -- --nocapture

# Build desktop frontend
npm --prefix apps/desktop run build
```

## 2. Native Desktop Installers (Requires Tauri 2 Crate Fetch & Signing)
```bash
# macOS (.dmg), Windows (.msi/.exe), Linux (.AppImage/.deb)
cd apps/desktop
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo tauri build
```

## 3. Manual Signed Updates (Zero Auto-Updater Network Polling)
1. Download the signed release installer manually.
2. Verify SHA-256 checksum (`shasum -a 256 <installer>`) and OS signature.
3. Install over the existing app; SQLCipher versioned migrations run safely on next unlock.

## 4. Signing Requirements
- **macOS:** Apple Developer ID Application cert + `notarytool` notarization.
- **Windows:** EV/OV Authenticode code-signing certificate (`signtool`).
- **Linux:** GPG-signed `.AppImage` / `.deb` checksums (`SHA256SUMS`).
