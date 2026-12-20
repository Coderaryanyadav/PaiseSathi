# Threat Model (Phase 21)

## Trust Boundaries
1. **Untrusted Input → `ps-extract` / `ps-ingest`:** Uploaded CSV, XLS/XLSX, PDF files (including malicious zip bombs, path traversal, DTD/XXE, malformed PDFs, oversized files).
2. **Frontend WebView (`apps/desktop`) → Tauri 2 IPC (`src-tauri`):** Strict 17-command surface; no raw SQL, no arbitrary filesystem paths, no shell execution.
3. **Device Disk → Encrypted Storage (`ps-storage` / `ps-family/locker`):** Protects against stolen laptop/phone via SQLCipher AES-256 + per-document AES-256-GCM with AAD.
4. **Profile A ↔ Profile B:** Mandatory `profile_id` scoping + explicit revocable `ConsentRecord` checks inside Rust.
5. **App ↔ External Network:** Enforced offline (`connect-src 'none'`, zero network/telemetry crates).

## Residual Risks / Assumptions
- OS-level root/kernel compromise or active keylogger while unlocked is outside application scope.
- SSD wear-leveling may retain erased flash blocks beyond application-level zero-overwrite deletion.
