# ADR-012: Encrypted Local Database — SQLite + SQLCipher
- **Status:** Proposed
- **Context:** Needs ACID batch writes (FR-70), indexed 200k-txn queries (SC-4), zero daemon, full-file encryption (NFR-2), and desktop+mobile portability.
- **Decision:** Use `rusqlite` with `bundled-sqlcipher` (AES-256 page encryption, WAL mode, `foreign_keys = ON`, `secure_delete = ON`, `synchronous = FULL`).
