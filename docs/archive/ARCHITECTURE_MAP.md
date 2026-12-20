# Architecture & Crate Dependency Map (Phase 22)

```text
Layer 0 (Leaf):        ps-domain · ps-security · ps-lang
Layer 1 (Core):        ps-rules · ps-storage · ps-extract · ps-family
Layer 2 (Services):    ps-audit · ps-ingest · ps-reconcile · ps-calc
Layer 3 (Query/Bridge):ps-query · ps-mobile-bridge
Layer 4 (Facade):      ps-engine (incl. ipc.rs)
Layer 5 (Shells):      apps/desktop (React/TS + Tauri 2 src-tauri/) · apps/mobile (Flutter)
```

*(Tightened in Phase 22: removed `ps-calc → ps-reconcile`, `ps-domain → rust_decimal`, `ps-engine → ps-lang`, `ps-mobile-bridge → ps-query`, and moved `ps-reconcile → ps-storage` to dev-only.)*
