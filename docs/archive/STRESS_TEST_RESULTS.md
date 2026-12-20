# Stress Test Results (Phase 26)

- **200,000 synthetic transactions (KPI + Money Story):** **1 ms** (`--release`), **0** panics, exact integer paise.
- **1,000-row single CSV extraction (`large_csv_parses_1000_rows_accurately`):** **PASS**, exact closing balance.
- **20-statement batch ingestion (`phase6_e2e_journey`):** **4 ms** (`--release`), **0** errors.
- **2 MiB XLSX zip bomb (`def005_rejects_xlsx_zip_bomb_ratio`):** **Rejected safely** before decompression.
- **Pending stress tests:** 100 real masked dense bank PDFs (~1,500 pages) with peak RSS profiling (< 1.5 GB ceiling) and concurrent Tauri WebView responsiveness during background ingestion.
