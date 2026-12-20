# Cross-Platform Financial Parity Report (Phase 17)

- **Single Source of Truth:** All desktop and mobile platforms compile the exact same pure-Rust crates (`ps-domain`, `ps-reconcile`, `ps-calc`, `ps-query`, `ps-rules`, `ps-family`, `ps-mobile-bridge`).
- **Verified Parity (macOS Apple Silicon):** `mobile_and_desktop_net_worth_are_identical` confirms identical integer-paise results (`MoneyPaise`). Zero floating-point math exists for currency, eliminating cross-CPU rounding drift.
- **Pending Runtime Verification:** Windows, Linux, Android, and iOS native binaries have not yet been executed on target OSes.
