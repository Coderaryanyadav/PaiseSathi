# Performance Baseline (Phase 26)

> **Environment:** macOS Apple Silicon, `rustc 1.100.1`, Node `v26.15.0`, offline build.

| Metric | Debug | `--release` (Current) | Spec Target |
| --- | --- | --- | --- |
| Ingest & extract 20 CSV statements (1,000 rows) | 23 ms | **4 ms** | < 60,000 ms |
| 12 KPIs + Monthly Money Story (**200,000 txns**) | 11 ms | **1 ms** | < 2,000 ms |
| Typed offline query (`Ask Paisa Saathi`) | < 1 ms | **< 1 ms (`0 ms`)** | < 3,000 ms |
| Full 14-step E2E (SQLCipher + Argon2id) | 140 ms | **20 ms** | — |
| Desktop JS bundle (`vite build`) | — | **239.42 kB** (**73.99 kB** gzip) | — |
| Desktop CSS bundle (`vite build`) | — | **6.69 kB** (**1.85 kB** gzip) | — |

*Not yet measured:* Cold/warm Tauri WebView startup, peak RSS/CPU during 100 real multi-page bank PDFs.
