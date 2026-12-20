# ADR-004: Immutable Source Records & Versioned Corrections
- **Status:** Accepted (Phase 0 baseline)
- **Context:** BR-6, FR-67–FR-69 require complete traceability, diff previews before replacement, and undoable modifications.
- **Decision:** Extracted rows live in an immutable `source_rows` table (`UPDATE` blocked by trigger). Normalized `transactions` rows are versioned (`logical_txn_key`, `version`, `is_active`, `superseded_by_id`) and linked many-to-many to `source_rows` via `transaction_sources`. Replacement statements preview Added/Removed/Changed diffs before applying.
- **Consequences:** Source provenance is never destroyed; overlapping file deletes only drop orphaned transactions; every edit is reversible via `audit_events`.
