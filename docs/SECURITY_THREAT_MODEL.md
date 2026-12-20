# Paisa Saathi — Security & Privacy Threat Model

> **Governing Principle:** *Data security (KSC-3) wins whenever any other requirement conflicts with it.*
> **Trust Boundary:** Everything stays strictly inside the user's device. There is **no** trusted remote server, **no** cloud backup, **no** telemetry endpoint, and **no** external AI API.

## 1. Assets to Protect
1. Encrypted SQLCipher financial database (`paisa_saathi.db`).
2. Encrypted Personal Financial Locker documents (FD receipts, policies, loan papers, optional original statements).
3. User PIN, derived Data Encryption Key (DEK), and one-time recovery key.
4. Profile isolation boundaries (`profile_id` + `consents`).
5. Memory buffers holding decrypted PDFs/balances during active session.
6. Local encrypted backups and device-to-device transfer archives.

## 2. Threat Matrix & Mitigations

| # | Threat | Severity | Mitigation | Verification Method |
| --- | --- | --- | --- | --- |
| T1 | **Local data theft** (stolen laptop/phone, copied files) | Critical | Full DB encryption (SQLCipher AES-256) + per-file AES-256-GCM Locker encryption; keys never stored in plaintext on disk. | Open DB & Locker blobs with standard `sqlite3`/hex viewer without PIN — must fail. |
| T2 | **Unauthorized profile access** (family member snooping) | High | Mandatory `profile_id` scoping in repository APIs; optional per-profile PIN; explicit revocable `consents` checked on every combined-view read (`NFR-11`). | Negative integration tests querying Profile B from Profile A context. |
| T3 | **PIN brute-force / offline cracking** | Critical | **Argon2id** KDF (memory-hard: ≥64 MiB, t=3, p=1; tuned for desktop/mobile). Exponential in-app backoff after failed attempts. Recommend 6+ digit PIN or passphrase. | Unit test verifying KDF params + lockout backoff; no plaintext PIN in DB/logs. |
| T4 | **Database extraction / forensic residue** | High | `PRAGMA secure_delete = ON;`, avoid writing decrypted PDFs or CSVs to `/tmp` (parse strictly in memory), `zeroize` key buffers and decrypted passwords on drop. | Static review ensuring no temp file creation; memory zeroization tests. |
| T5 | **Document leakage** (Locker files, screenshots, exports) | High | Locker blobs stored with opaque UUID filenames (no bank/person names in path), AES-256-GCM encrypted with unique 96-bit nonce + AAD (`profile_id|doc_id`). Exports require explicit PIN/confirmation. | Inspect Locker directory filenames & contents on disk. |
| T6 | **Encryption key compromise / rotation** | Critical | **Envelope encryption** (see §3): changing PIN only re-wraps the DEK, without re-encrypting 300 MB of Locker blobs. One-time recovery key also wraps DEK (no cloud backdoor). | Unit test: rotate PIN, verify old PIN fails, new PIN decrypts existing Locker blob. |
| T7 | **Malicious / malformed uploaded files** (zip bomb, parser DoS, corrupt PDF) | High | Pre-parse checks: max file size (25 MB), max pages (500), ZIP decompression ratio limit for XLSX (max 50:1 / 100 MB expanded), per-file worker isolation (`catch_unwind` / separate task) so one bad file never crashes the app (`NFR-7`). | Fuzz/negative test suite with truncated PDF, zip-bomb XLSX, binary masquerading as CSV. |
| T8 | **Injection attacks** (SQLi, XSS, CSV formula injection) | High | 100% parameterized SQL queries (`rusqlite` params); React auto-escaping + strict CSP (`script-src 'self'`); neutralize `=`, `+`, `-`, `@` prefixes on any CSV export. | Static clippy/grep review + injection payload tests in descriptions/filenames. |
| T9 | **Dependency vulnerabilities** | Medium | Minimal dependency tree; lockfiles committed (`Cargo.lock`, `pnpm-lock.yaml`); dev-time `cargo audit` & `npm audit` before every release; pin exact versions. | Audit report attached to every release gate. |
| T10 | **Unauthorized network connections** | Critical | Zero HTTP/network crates in `crates/ps-*`; Tauri CSP `connect-src 'none'; default-src 'self'; img-src 'self' data:;`; no remote fonts/CDNs/analytics. | Runtime network-silence verification (see §6). |
| T11 | **Interrupted writes / power cut** | High | SQLite WAL + `PRAGMA synchronous = FULL;` + single ACID transaction per upload batch (`FR-70`); `upload_batches` checkpoint resumes safely via SHA-256 fingerprints (`SC-2`). | Simulated mid-batch crash test confirms zero half-written statements. |

## 3. Envelope Encryption & Key Hierarchy

```mermaid
flowchart TD
    PIN["User PIN / Passphrase"] -->|"Argon2id (unique salt)"| KEK["Key Encryption Key (KEK, 256-bit)"]
    REC["One-Time Recovery Key (256-bit random)"] -->|"HKDF-SHA256"| RKEK["Recovery KEK (256-bit)"]
    KEK -->|"AES-256-GCM unwrap"| DEK["Master Data Encryption Key (DEK, 256-bit)"]
    RKEK -->|"AES-256-GCM unwrap"| DEK
    DEK -->|"SQLCipher key"| DB["paisa_saathi.db"]
    DEK -->|"HKDF per doc_id"| LKEY["Document Encryption Key"]
    LKEY -->|"AES-256-GCM + AAD"| BLOB["Locker Blob (UUID filename)"]
```

- **Why envelope encryption?**
  - Changing PIN is instant (only re-wraps the 32-byte DEK).
  - Supports an optional printable recovery key without a server or backdoor (`ADR-008`).
  - Every Locker blob has a distinct derived key and nonce, binding ciphertext to `(profile_id, doc_id)` via Associated Authenticated Data (AAD) to prevent blob-swapping attacks.

## 4. Logging & Privacy Hygiene
- Structured logger uses an **explicit allow-list** of safe fields: `event_code`, `module`, `duration_ms`, `row_count`, `batch_id`, `error_kind`.
- **Forbidden in logs:** amounts, balances, descriptions, payees, names, PANs, Aadhaar, account numbers, PDF passwords, file contents, PINs, keys.

## 5. Secure Backup, Restore & Deletion
- **Encrypted Backup (`FR-56`):** Packages DB snapshot (`VACUUM INTO`) + Locker blobs into a single AES-256-GCM encrypted archive wrapped with a user-chosen backup passphrase via Argon2id. Verified with authenticated tag before restore overwrites local data.
- **Archive Older Years (`SC-6`):** Same encrypted archive format, preserving summarized totals and KPIs inside the active DB.
- **Secure Deletion:** `PRAGMA secure_delete = ON;` zeroes freed SQLite pages. Locker blob removal overwrites the file with zeros, flushes (`sync_all`), and unlinks (noting OS SSD wear-leveling caveat honestly in documentation).

## 6. Verifying Zero External Network Connections (`KSC-3`)
1. **Static verification (CI/local):** Inspect `Cargo.lock` & `package.json` for banned crates/packages (`reqwest`, `hyper`, `ureq`, `axios`, analytics SDKs). Verify Tauri CSP contains `connect-src 'none'`.
2. **Runtime verification (pre-release):** Run the packaged app inside an OS firewall/sandbox with outbound traffic blocked (or capture via `lsof -i` / OS packet filter / macOS Little Snitch / Linux `unshare --net`) while executing upload, reports, queries, Locker, rules, and local backup. **Pass criterion:** 0 outbound DNS queries, 0 TCP/UDP packets.
