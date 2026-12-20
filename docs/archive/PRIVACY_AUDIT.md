# Privacy Audit (Phase 24)

- **Log Redaction:** `LOG_LEAK_SCAN=CLEAN` — zero `println!`, `eprintln!`, or `dbg!` statements across all 14 Rust crate `src/` trees and `src-tauri/src/`. Structured `SafeLogEvent` uses an allow-list of non-sensitive fields only.
- **Account Masking:** `MaskedLast4` enforces at most 4 ASCII digits; SQLite CHECK constraint `length(last4) <= 4` blocks full account numbers.
- **Profile Isolation & Consent:** Every storage read requires `ProfileId`. Combined family views omit non-consenting profiles (`build_combined_overview`). Consent grant/revoke/delete logged in audit trail.
- **AI Privacy:** Zero external AI calls. `ps-query` runs strictly locally, read-only, deterministic, ignores prompt injections, and distinguishes `Estimate` from `Statement` facts.
- **Open Privacy Item:** `SEC-21-02` — persist `IpcService` in-memory `reminders` inside SQLCipher scoped by `profile_id`.
