# Dependency & Supply-Chain Risk Register (Phase 21)

| Dependency | Role | Risk Level | Notes |
| --- | --- | --- | --- |
| `rusqlite` (`0.32`, `bundled-sqlcipher`) | Encrypted SQLite | Medium (C code) | Links Homebrew `openssl@3`; requires periodic CVE check |
| `argon2` (`0.5`), `aes-gcm` (`0.10`), `hkdf` (`0.12`), `sha2` (`0.10`), `zeroize` (`1`) | Cryptography | Low | RustCrypto audited pure-Rust crates |
| `lopdf` (`0.34`) | PDF parsing | Medium | Untrusted binary parser; wrapped in size/page limits + `catch_unwind` |
| `calamine` (`0.40`) + `zip` (`9`) | XLSX/XLS parsing | Medium | Guarded by pre-parse zip-bomb, entry-count, path-traversal, and XXE checks |
| `csv` (`1`), `rust_decimal` (`1`), `chrono` (`0.4`), `serde` (`1`) | Core data | Low | Mature, widely audited Rust ecosystem crates |
| Network / telemetry crates | **None** | **None** | `RUST_NETWORK_AUDIT=PASS` (0 matches in `Cargo.lock`) |

*Advisory DB scanning via `cargo-audit` / `cargo-deny` has NOT been executed yet (tools not installed locally).*
