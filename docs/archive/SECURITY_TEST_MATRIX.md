# Security Test Matrix (Phase 21)

| Control | Test | Result |
| --- | --- | --- |
| Timed PIN rate limiting (no permanent DoS) | `sec_21_01_rate_limit_enforces_timed_backoff_without_permanent_lockout` | **PASS** |
| Wrong PIN & recovery key rejection | `envelope_keystore_roundtrip_and_wrong_pin_rejected` | **PASS** |
| PIN rotation invalidates old PIN | `pin_rotation_preserves_dek_and_invalidates_old_pin` | **PASS** |
| SQLCipher unreadable without key | `encrypted_db_rejects_wrong_key_and_runs_migrations` | **PASS** |
| Immutable `source_rows` & append-only `audit_events` | `audit_events_are_append_only_and_source_rows_immutable` | **PASS** |
| Profile isolation (DB & combined view) | `profile_isolation_enforced_strictly`, `enforces_6_profile_limit_and_consent_isolation_and_joint_dedup` | **PASS** |
| Locker AAD swap & cross-profile rejection | `locker_blob_aad_prevents_swapping`, `locker_encryption_pin_isolation_search_and_secure_delete` | **PASS** |
| IPC session lock, expiry & path traversal | `unauthorized_calls_and_session_expiry_are_rejected`, `path_traversal_invalid_inputs_and_duplicate_ingest_rejected` | **PASS** |
| XLSX zip bomb, path traversal & XXE | `def005_rejects_xlsx_zip_bomb_ratio`, `phase13_rejects_zip_path_traversal_and_xml_entity_payloads` | **PASS** |
| Prompt injection immunity | `twenty_custom_queries_and_edge_cases` | **PASS** |
| Static `unsafe`/SQLi/shell/`/tmp/` scan | `STATIC_DANGER_SCAN=CLEAN` | **PASS** |
