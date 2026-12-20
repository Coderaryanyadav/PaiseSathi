# Paisa Saathi — Agent & Engineering Instructions

> Source of Truth: `Paisa Saathi - Requirements document FINAL.pdf`

## Non-Negotiable Product Principles
1. **100% offline & zero cloud:** No network crates, no cloud AI, no telemetry, no remote fonts, no auto-updaters. CSP enforces `connect-src 'none'`.
2. **Exact financial math:** Use `MoneyPaise(i64)` and `rust_decimal::Decimal`. Never use `f32`/`f64` for currency.
3. **Every rupee counted once:** Preserve genuine repeated transactions (`occurrence_ordinal`); link matched movements without deleting original rows.
4. **Immutable provenance & audit:** `source_rows` are immutable; `audit_events` are append-only; every edit is reversible.
5. **Security first:** SQLCipher AES-256, production Argon2id (`65_536 KiB, t=3, p=1`), `ZeroizeOnDrop` DEK, least-privilege Tauri 2 capabilities (`core:default` only), masked `last4` account numbers.
6. **Honesty:** Never invent financial figures, never claim a test/scan/installer ran unless verified by live command output.

## Required Commands Before Completing Any Change
```bash
# Rust tests (offline)
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline

# Rust linting (Clippy)
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo clippy --workspace --all-targets --offline

# Desktop UI typecheck & production build
npm --prefix apps/desktop run build
```

## Architecture Boundaries
- `crates/ps-*` (14 pure-Rust crates) hold **all** financial logic, extraction, reconciliation, crypto, storage, rules, queries, family/Locker, and mobile bridge.
- `apps/desktop` (React/TS + Tauri 2 `src-tauri/`) performs **zero** financial math and **zero** client-side auth.
- `apps/mobile` (Flutter) reuses `crates/ps-mobile-bridge` via C-ABI FFI.
- Language packs live purely in `packs/lang/{en,hi,mr,gu}.json`.

## Key Documentation
- `docs/DEVELOPMENT_WORKFLOW.md`
- `docs/QUALITY_GATES.md`
- `docs/ENGINEERING_SKILLS_REGISTER.md`
- `docs/KNOWN_DEFECTS.md`
