# Desktop IPC Architecture (Tauri 2 + `ps-engine::ipc`)

> **Zero Business Logic in TypeScript:** Every financial operation, auth check, session timeout, rule preview, and query executes strictly in pure Rust (`crates/ps-engine/src/ipc.rs`).

## 1. Layers
1. **Frontend (`apps/desktop/src/api.ts`)**: Strongly-typed 1:1 wrappers over Tauri `invoke(...)`. Refuses to fake authentication when run outside a Tauri desktop runtime.
2. **Tauri 2 Thin Router (`apps/desktop/src-tauri/src/main.rs`)**: Registers exactly 17 explicit commands (`engine_status`, `engine_init_first_run`, `engine_unlock`, `engine_lock`, `profile_list`, `profile_update_prefs`, `profile_undo_prefs`, `account_create`, `account_list`, `ingest_files`, `reminder_add`, `reminder_toggle_done`, `snapshot_get`, `query_ask`, `rules_list`, `rules_preview`, `locker_search`). Zero raw SQL, zero arbitrary file paths, zero shell execution.
3. **Stateful IPC Service (`crates/ps-engine/src/ipc.rs`)**: Holds `PaisaEngine` (SQLCipher + Argon2id), 15-minute inactivity `session_ttl`, `RuleEngine`, `reminders`, `FinancialLocker`, and duplicate fingerprint registry.
4. **Structured Error Contract**: `IpcError { code, message }` (`SESSION_LOCKED`, `SESSION_EXPIRED`, `RATE_LIMITED`, `INVALID_PIN`, `INVALID_FILENAME`, `INVALID_LAST4`, `BATCH_LIMIT`, etc.).
5. **Offline Security**: CSP `connect-src 'none'`; zero HTTP/telemetry crates.
