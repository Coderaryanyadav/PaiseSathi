# Phase 11 — Mobile Architecture & Readiness (FR-53, FR-54)

> **Core Rule:** Zero rewritten financial math. Android and iOS reuse the exact same pure-Rust crates (`ps-domain`, `ps-security`, `ps-storage`, `ps-extract`, `ps-ingest`, `ps-reconcile`, `ps-calc`, `ps-query`, `ps-rules`, `ps-lang`, `ps-family`).

## 1. Shared Engine Strategy
- `crates/ps-mobile-bridge` provides the platform-neutral boundary:
  - `PlatformKeyStore` trait → maps to **iOS Keychain** & **Android Keystore** on native devices.
  - `MobileLimits` matching the spec's Phase 2 limits (`150 MB`/profile, `20` files/batch, `50 MB`/batch, `100,000` txns/profile).
  - `LaptopMobilePackage` → authenticated **Argon2id + AES-256-GCM** local transfer with SHA-256 checksum, schema-version guard, and strict profile isolation (`FR-54`).
- **UI Framework Options (both toolchains installed on this dev machine):**
  - **Tauri 2 Mobile** — directly reuses `apps/desktop` React/TS components adapted with mobile bottom-tab navigation.
  - **Flutter + `flutter_rust_bridge`** — native mobile UX reusing the exact same Rust core crates.

## 2. Honest Status
- **Implemented & tested:** `ps-mobile-bridge` (parity with desktop `ps-calc`, mobile limits, encrypted transfer auth/integrity/schema/profile checks).
- **Not yet built:** Native Android (`.apk`/`.aab`) and iOS (`.ipa`) UI shells, device Keychain/Keystore/biometric adapters, multi-screen-size testing, and on-device mobile performance benchmarks.
