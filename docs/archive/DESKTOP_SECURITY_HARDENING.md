# Desktop Security Hardening Report (Phase 15)

## Tauri 2 Least-Privilege Configuration
- **Capabilities:** [default.json](file:///Users/aryanyadav/Desktop/PROJECTS/PaisaSathi/apps/desktop/src-tauri/capabilities/default.json) grants **only** `core:default`. Zero filesystem (`fs:*`), shell (`shell:*`), HTTP (`http:*`), or external opener permissions.
- **CSP:** `default-src 'self'; connect-src 'none'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none';`
- **Command Surface:** Exactly 17 strongly-typed commands in [src-tauri/src/main.rs](file:///Users/aryanyadav/Desktop/PROJECTS/PaisaSathi/apps/desktop/src-tauri/src/main.rs) delegating to `ps_engine::ipc::IpcService`.
- **No auto-updater** polling external servers (`ADR-011`).

## Cryptography & Session Controls
- **DB:** SQLCipher AES-256 (`foreign_keys=ON`, `WAL`, `synchronous=FULL`, `secure_delete=ON`).
- **Keystore & Transfer:** Production Argon2id (`65_536 KiB, t=3, p=1`), `ZeroizeOnDrop` DEK, printable recovery key, rate limiting (`RATE_LIMITED`), 15-minute session TTL (`SESSION_EXPIRED`).
- **Locker:** Per-document HKDF subkey + AES-256-GCM + AAD (`profile_id|doc_id`), zero-overwrite delete.
- **Documents:** XLSX zip-bomb (50:1, 100 MiB), entry-count (2,000), path-traversal, and XXE checks; PDF 25 MiB cap and pure in-memory parsing.

## Open Items (Do NOT Declare Production-Ready Yet)
- Code signing & notarization (Apple Developer ID / Windows Authenticode).
- Packaging & testing fresh install, upgrade, migration, and uninstall on Windows, macOS, and Linux.
- Runtime OS packet capture on the compiled desktop binary.
- `cargo audit` CVE scan against updated RustSec advisory DB.
