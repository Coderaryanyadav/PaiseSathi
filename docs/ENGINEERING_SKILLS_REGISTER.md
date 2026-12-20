# Engineering Skills & Tooling Register (Phase 19)

> **Active Agent Environment:** Google Antigravity (macOS Apple Silicon). Supports built-in skills, `AGENTS.md`, subagents (`self`, `research`, `browser`), and local CLI execution.

## Installed & Verified Local Engineering Tools

| Tool | Version / Status | Used For | Execution Command |
| --- | --- | --- | --- |
| `rustc` / `cargo` | `1.100.1` (**Installed**) | Builds, unit/integration/release tests | `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline` |
| `cargo-clippy` | `0.1.100` (**Installed & Executed**) | Static Rust lints & code quality | `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo clippy --workspace --all-targets --offline` |
| `rustfmt` | **Installed** | Code formatting | `cargo fmt --check` |
| `node` / `npm` / `tsc` / `vite` | `v26.15.0` (**Installed & Executed**) | Frontend strict typecheck & build | `npm --prefix apps/desktop run build` |
| `flutter` / `dart` | **Installed** | Future Phase 2 mobile builds | `flutter test` / `flutter build` |
| `xcodebuild` / `swift` | **Installed** | macOS/iOS builds & signing | Xcode CLI |
| OpenJDK 21 / Android SDK / `adb` / `sqlite3` | **Installed** | Android builds & DB inspection | SDK tools |
| `tesseract` | **Installed** | Optional deferred OCR spike (`ADR-003`) | Local CLI |

## Missing Tools (Documented — Not Installed Without Approval)
- `cargo-audit` (official RustSec advisory scanner: `cargo install cargo-audit` — requires network/approval for advisory DB updates).
- `cargo-deny` (dependency license/advisory/ban policy enforcement).
- `@playwright/test` + `axe-core` (automated browser E2E & WCAG accessibility checks).

## Marketplace Plugins Evaluated & Rejected
- Cloud/SaaS plugins (`orca-security`, `clerk`, `databricks`, `stripe`, `testmu-ai`) were **rejected** because they violate KSC-3 (strictly offline, zero cloud).

## Execution Log (Phase 19)
- Ran `cargo clippy --workspace --all-targets --offline` → **0 errors**, caught minor `collapsible_str_replace` in `crates/ps-extract/src/parse_util.rs` (**fixed**), digit-grouping style hints in tests, and unused deps.
- Ran `cargo test --workspace --offline` → **67 passed, 0 failed**.
- Ran `npm --prefix apps/desktop run build` → **PASS**.
