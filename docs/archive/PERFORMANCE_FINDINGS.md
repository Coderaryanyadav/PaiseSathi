# Performance Findings (Phase 26)

1. **No bottleneck found in core math or query paths:** 200,000-txn KPI + Money Story completes in **1 ms** in `--release`; typed EN/HI query in **< 1 ms**.
2. **Database indexes verified (11 indexes in `migrations.rs`):** Includes `idx_txn_profile_acct_date`, `idx_txn_match_lookup`, `idx_txn_category_date`, `idx_docs_unique_sha256`, `idx_audit_profile_time`, `idx_rules_lookup`.
3. **Frontend bundle is lean:** **73.99 kB** gzipped JS + **1.85 kB** gzipped CSS (zero charting/UI bloat, zero remote fonts).
4. **Potential future bottleneck (unmeasured):** Real multi-page dense bank PDF extraction via `lopdf` (will need profiling & optional `pdfium` swap when real masked PDFs arrive) and large `Vec<u8>` cloning inside `IngestionBatch::process_next` if 50 × 25 MB files are queued simultaneously.
