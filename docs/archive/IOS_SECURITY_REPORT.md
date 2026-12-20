# iOS Security Report (Phase 16)

## Designed Controls
- Encrypted SQLCipher DB stored in app sandbox `Application Support/` with `NSFileProtectionComplete` and `NSURLIsExcludedFromBackupKey = true` (no iCloud backup).
- Wrapped DEK stored in **iOS Keychain** (`kSecAttrAccessibleWhenUnlockedThisDeviceOnly`).
- Optional Face ID / Touch ID (`LocalAuthentication`), falling back to Argon2id PIN.
- Zero outbound network usage (ATS strict / offline-only).
- Authenticated local transfer verified in `ps-mobile-bridge`.

## Honest Verification Status
- **Verified in Rust:** Core transfer/crypto/isolation/parity tests pass (`ps-mobile-bridge`).
- **Not yet verified on device:** iOS Keychain binding, Face ID prompt, Xcode archive, and signed `.ipa` generation.
