# Data Flow Map (Phase 24)

```text
User File (CSV/XLS/XLSX/PDF)
  → ps-ingest (in-memory bytes, basename sanitized, SHA-256 fingerprint)
  → ps-extract (pure in-memory parsing, zero /tmp/ files, zip-bomb/XXE guards)
  → ps-reconcile (occurrence-aware dedup, transfer/FD/balance checks)
  → ps-storage (SQLCipher AES-256, immutable source_rows, append-only audit_events)
  → ps-calc (deterministic integer-paise KPIs, Calendar, Money Story)
  → ps-query (deterministic EN/HI parser, zero LLM, zero external APIs)
  → apps/desktop (React/TS via typed Tauri 2 IPC, CSP connect-src 'none')

Locker Documents
  → ps-family::locker (HKDF per-doc subkey + AES-256-GCM + AAD → opaque UUID .enc file)

Local Backups / Family / Mobile Transfer
  → ps-family::transfer / ps-mobile-bridge (Argon2id 64 MiB + AES-256-GCM + SHA-256)
```
