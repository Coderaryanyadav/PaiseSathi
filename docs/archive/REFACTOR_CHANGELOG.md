# Refactor Changelog (Phase 22)

## Removed Unused Dependencies & Warnings (6 → 0)
1. `Cargo.toml`: Removed unused `workspace.package.rust-version`.
2. `crates/ps-calc/Cargo.toml`: Removed unused `ps-reconcile` dependency.
3. `crates/ps-domain/Cargo.toml`: Removed unused `rust_decimal` dependency.
4. `crates/ps-engine/Cargo.toml`: Removed unused `ps-lang` dependency.
5. `crates/ps-mobile-bridge/Cargo.toml`: Removed unused `ps-query` dependency.
6. `crates/ps-reconcile/Cargo.toml`: Moved `ps-storage` from `[dependencies]` to `[dev-dependencies]` (used only by `adversarial_integrity.rs`).

## Verification
- `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline --quiet` → **exit 0, 68 passed, 0 failed** (3 minor test-only unused-dependency warnings remain: `ps-engine → ps-reconcile`, `ps-reconcile → ps-security`, `ps-reconcile → rusqlite`).
- `npm --prefix apps/desktop run build` → **PASS (277 ms)**.
