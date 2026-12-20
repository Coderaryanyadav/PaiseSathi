# Mobile Build & Release Guide (Phase 16)

## Prerequisites (Verified Installed Locally)
- `flutter` / `dart` (`/opt/homebrew/bin/flutter`)
- `xcodebuild` / `swift` (`/usr/bin/xcodebuild`)
- OpenJDK 21 + Android SDK (`~/Library/Android/sdk`)
- `rustc 1.100.1` + `cargo` (cross-compile targets needed: `aarch64-apple-ios`, `aarch64-linux-android`, `armv7-linux-androideabi`)

## Build Steps (To Run Once Targets & Signing Are Configured)
1. Cross-compile `crates/ps-mobile-bridge` as staticlib/XCFramework (iOS) and `.so` via `cargo-ndk` (Android).
2. Run `flutter pub get` inside `apps/mobile/`.
3. Build release artifacts: `flutter build apk --release` / `flutter build appbundle --release` / `flutter build ipa --release`.
4. Verify `android:allowBackup="false"`, zero `INTERNET` permission, and `NSURLIsExcludedFromBackupKey = true`.
5. Run golden-dataset parity check on real Android and iOS devices before release.
