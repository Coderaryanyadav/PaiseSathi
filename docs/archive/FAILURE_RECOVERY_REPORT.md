# Failure & Recovery Test Report (Phase 23)

| Failure Scenario | Test | Expected | Result |
| --- | --- | --- | --- |
| Corrupted DB file on disk | `corrupted_database_file_fails_cleanly_without_silent_reset` | Fails loudly; preserves raw bytes; never creates blank DB | **PASS** |
| Malformed `keystore.json` | `malformed_keystore_json_fails_cleanly_on_startup` | Clean `Err` on startup | **PASS** |
| Forgotten PIN recovery | `recovery_key_unwraps_dek_when_pin_is_forgotten` | Wrong PIN/key rejected; valid recovery key unwraps DEK | **PASS** |
| Corrupt & empty files in IPC batch | `batch_upload_isolates_corrupt_and_empty_files_without_stopping_valid_ones` | Bad files error individually; `good.csv` succeeds | **PASS** |
| 1-bit tampered encrypted backup | `tampered_encrypted_backup_ciphertext_is_rejected_by_aead` | AEAD tag rejects tampered bundle | **PASS** |
| Interrupted SQLCipher batch write | `t15_interrupted_batch_save_is_atomic_in_encrypted_db` | Rolled back completely (`0` partial rows) | **PASS** |
| Repeated wrong PIN (rate limit) | `sec_21_01_rate_limit_enforces_timed_backoff_without_permanent_lockout` | Timed backoff enforced cleanly | **PASS** |
