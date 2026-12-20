# End-to-End Test Plan (Phase 23)

- **Automated Core Engine Journeys:**
  1. `phase6_e2e_journey.rs` — 14-step journey (first launch, profile, language, 3 banks + FD + MF + broker + loan + card + insurance, dupes, transfer single-counting, KPIs, Calendar, Money Story, EN/HI Ask, lock/wrong-PIN/unlock persistence).
  2. `phase12_ipc_integration.rs` — IPC auth, session expiry, path traversal rejection, invalid `last4`, duplicate detection, reminder toggle, snapshot, query, pref undo, restart persistence.
  3. `phase23_failure_and_recovery.rs` — Corrupted DB, malformed keystore, recovery key, batch error isolation, tampered backup ciphertext.
- **Not Yet Automated:** Full browser/Tauri GUI clicks via Playwright (`@playwright/test` not installed) and real Android/iOS device E2E.
