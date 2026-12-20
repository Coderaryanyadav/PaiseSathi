# Desktop Integration Matrix (Phase 12)

| Frontend Operation / Screen | IPC Command | Rust Backend Module | Verification Status |
| --- | --- | --- | --- |
| Status / Session expiry check | `engine_status` | `ps-engine::ipc::IpcService::status` | **Tested (`phase12_ipc_integration`)** |
| First-run PIN setup & recovery key | `engine_init_first_run` | `ps-engine::initialize_first_run` | **Wired** |
| PIN unlock + backoff rate limit | `engine_unlock` | `ps-engine::unlock` | **Tested (`phase12_ipc_integration`)** |
| Lock / logout (DEK zeroized) | `engine_lock` | `ps-engine::lock` | **Tested** |
| Profile list / prefs / undo | `profile_list`, `profile_update_prefs`, `profile_undo_prefs` | `ps-storage`, `ps-audit` | **Tested** |
| Accounts CRUD (last4 validated) | `account_create`, `account_list` | `ps-storage` | **Tested** |
| Upload & Review (path-traversal safe) | `ingest_files` | `ps-ingest`, `ps-extract` | **Tested (incl. duplicate & `../../etc/passwd` rejection)** |
| Financial Calendar | `reminder_add`, `reminder_toggle_done` | `ps-calc::calendar` | **Tested** |
| My Money Today & Money Story | `snapshot_get` | `ps-calc::kpi`, `ps-calc::money_story` | **Tested (`₹2,50,000` net worth verified)** |
| Ask Paisa Saathi (EN/HI) | `query_ask` | `ps-query` | **Tested** |
| Rules list & impact preview | `rules_list`, `rules_preview` | `ps-rules::engine` | **Wired** |
| Personal Financial Locker search | `locker_search` | `ps-family::locker` | **Wired** |
| Native WebView bundle (`.dmg`/`.msi`/`.AppImage`) | `cargo tauri build` | Tauri 2 CLI | **Pending offline Tauri crate fetch & signing** |
