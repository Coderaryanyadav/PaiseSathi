# Android Security Report (Phase 16)

## Designed Controls
- Encrypted SQLCipher DB stored in app-private internal storage (`Context.getFilesDir()`), excluded from Android Auto Backup (`android:allowBackup="false"`).
- Wrapped DEK stored using **Android Keystore** (hardware-backed where available) via `PlatformKeyStore` trait.
- Optional `BiometricPrompt` gating Keystore unwrap, falling back to Argon2id PIN.
- Zero `INTERNET` permission in `AndroidManifest.xml` (enforces KSC-3 at OS level!).
- Authenticated local transfer verified in `ps-mobile-bridge` (wrong passphrase, tampered checksum, incompatible schema, and cross-profile imports all rejected).

## Honest Verification Status
- **Verified in Rust:** Core transfer/crypto/isolation/parity tests pass (`ps-mobile-bridge`).
- **Not yet verified on device:** Android Keystore binding, `BiometricPrompt`, `AndroidManifest.xml` OS build, and APK/AAB generation.
