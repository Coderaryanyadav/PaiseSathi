# Development Workflow (Phase 19)

1. **Read & Scope:** Check the authoritative requirement IDs (`BR`, `KSC`, `UX`, `FR`, `NFR`, `SC`) in `docs/REQUIREMENTS_TRACEABILITY.md` and `AGENTS.md`.
2. **Design First:** Record any non-obvious trade-off or ambiguity as an ADR in `docs/ARCHITECTURE_DECISIONS/`.
3. **Implement in Correct Layer:** Never place financial math in React/TS or Dart. Keep all logic in `crates/ps-*`.
4. **Verify Offline:**
   - `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline`
   - `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo clippy --workspace --all-targets --offline`
   - `npm --prefix apps/desktop run build`
5. **Audit Honesty:** Run static network-ban check on `Cargo.lock` and `apps/desktop/src`. Report only what actually executed.
6. **Update Docs:** Update `docs/KNOWN_DEFECTS.md` and traceability when requirements or defects change status.
