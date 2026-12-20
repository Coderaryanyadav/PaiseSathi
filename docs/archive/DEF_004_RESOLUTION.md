# DEF-004 Resolution Report

## Defect
Previously, `apps/desktop/src/App.tsx` unlocked the UI when `pinInput.trim().length >= 4` without verifying the PIN against `ps-engine`.

## Resolution
1. Removed the client-side PIN check from `apps/desktop/src/App.tsx`.
2. Implemented a full, tested, strongly-typed IPC service (`crates/ps-engine/src/ipc.rs`) with real Argon2id PIN verification, rate-limiting backoff (`RATE_LIMITED`), 15-minute inactivity session expiration (`SESSION_EXPIRED`), zeroized DEK lock (`engine_lock`), filename traversal rejection (`INVALID_FILENAME`), and masked `last4` enforcement (`INVALID_LAST4`).
3. Connected `apps/desktop/src-tauri/src/main.rs` directly to `IpcService` with 17 explicitly registered commands and CSP `connect-src 'none'`.
4. Connected `apps/desktop/src/api.ts` 1:1 to those commands. Standalone browser previews honestly refuse unlock instead of simulating authentication.

## Remaining Packaging Step
Fetching Tauri 2 crates (`cargo tauri build`) to produce signed `.dmg` / `.msi` / `.AppImage` installers has not yet been executed in this offline environment.
