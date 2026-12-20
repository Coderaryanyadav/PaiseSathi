# Performance Benchmarks — Debug vs. Optimized Release (Phase 15)

> **Environment:** macOS (Apple Silicon, `rustc 1.100.1`, offline build)
> **Command:** `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --release -p ps-engine --test phase6_e2e_journey --offline -- --nocapture`

| Benchmark | Debug Build | Optimized `--release` | Spec Target | Status |
| --- | --- | --- | --- | --- |
| Ingest & extract 20 CSV statements (1,000 rows) | 23 ms | **4 ms** | < 60,000 ms | **PASS** |
| Compute 12 KPIs + Monthly Money Story (**200,000 txns**) | 11 ms | **2 ms** | < 2,000 ms | **PASS** |
| Offline typed query (`Ask Paisa Saathi`) | < 1 ms (`0 ms`) | **< 1 ms (`0 ms`)** | < 3,000 ms | **PASS** |
| End-to-end 14-step test (incl. SQLCipher + Argon2id) | 140 ms | **30 ms** | — | **PASS** |

*Pending:* Real 100-statement multi-page Indian bank PDF benchmark & peak RSS measurement (requires masked real PDFs).
