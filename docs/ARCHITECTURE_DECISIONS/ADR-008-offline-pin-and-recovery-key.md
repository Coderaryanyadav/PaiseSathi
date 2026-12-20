# ADR-008: Offline Envelope Encryption, PIN & One-Time Recovery Key
- **Status:** Proposed
- **Context:** KSC-3 forbids cloud recovery/backdoors while NFR-2 requires encryption and PIN lock.
- **Decision:** Use envelope encryption: random 256-bit DEK wraps SQLCipher DB and derives per-document AES-256-GCM keys via HKDF. User PIN derives KEK via **Argon2id** to wrap DEK. Offer a printable/savable one-time 256-bit recovery key (no server backdoor). Changing PIN re-wraps DEK instantaneously.
