# Extraction Benchmarks (Actual Measurements)

> Measured on macOS (Apple Silicon, unoptimized debug build, `cargo test --offline`).

| Corpus / Benchmark | Time | Result | Target |
| --- | --- | --- | --- |
| 20 synthetic bank CSVs (1,000 rows total) | **23 ms** | 100% exact paise | < 60,000 ms |
| Single 1,000-row bank CSV | **< 20 ms** | 1,000/1,000 rows, exact closing balance | — |
| 200,000-txn KPI + Monthly Money Story | **11 ms** | Exact integer paise | < 2,000 ms |
| Offline typed query (`Ask Paisa Saathi`) | **< 1 ms** | Exact verified answer | < 3,000 ms |

*Real dense multi-page Indian bank PDF benchmarks (100 statements / ~1,500 pages) and peak RSS memory profiling require user-supplied masked real PDF samples.*
