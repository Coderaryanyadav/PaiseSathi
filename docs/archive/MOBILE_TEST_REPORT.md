# Mobile Test Report (Phase 16)

## Verified Automated Tests (`ps-mobile-bridge`)
- `mobile_limits_match_spec_phase2`: **PASS** (`150 MB`, `20` files/batch, `100,000` txns)
- `desktop_mobile_transfer_verifies_auth_integrity_schema_and_profile`: **PASS** (happy path, wrong passphrase, cross-profile mismatch, schema version 99, tampered SHA-256)
- `mobile_and_desktop_net_worth_are_identical`: **PASS** (exact parity via shared `ps-calc`)
- `ffi::tests::c_abi_exports_match_mobile_limits`: **PASS**

## Not Yet Executed (Honest Status)
- **No `.apk`, `.aab`, or `.ipa` artifact exists yet.**
- Emulator/physical device tests (low storage, killed import, device restart, biometric failure, permission denial, VoiceOver/TalkBack, screen sizes) remain pending until native Flutter/Gradle/Xcode builds run with platform dependencies.
