# Phase 1a — Test, Security & Benchmark Report

> **Date:** 2026-12-21
> **Environment:** macOS (Apple Silicon / Homebrew `rustc 1.100.1`, `node v26.15.0`, `openssl@3 3.5.10`)
> **Mode:** Offline debug build (`cargo test --workspace --offline`)

## 1. Automated Test Results (46 Passed, 0 Failed)

| Crate / Suite | Tests | Status |
| --- | --- | --- |
| `ps-domain` | 4 | **PASS** |
| `ps-security` | 4 | **PASS** |
| `ps-storage` | 5 | **PASS** |
| `ps-lang` | 1 | **PASS** |
| `ps-rules` | 1 | **PASS** |
| `ps-extract` | 3 | **PASS** |
| `ps-ingest` (`phase2_ingestion.rs`) | 9 | **PASS** |
| `ps-reconcile` (`adversarial_integrity.rs`) | 12 | **PASS** |
| `ps-calc` (`phase4_kpis_and_story.rs`) | 2 | **PASS** |
| `ps-query` (`phase5_queries.rs`) | 2 | **PASS** |
| `ps-engine` (unit + `phase6_e2e_journey.rs`) | 3 | **PASS** |
| **Total** | **46** | **ALL PASS** |

## 2. Actual Performance Measurements (Unoptimized Debug Build)

| Benchmark | Measured | Target | Status |
| --- | --- | --- | --- |
| Ingest & extract 20 synthetic CSV statements (1,000 rows) | **23 ms** | < 60,000 ms | **PASS** |
| Compute 12 KPIs + Monthly Money Story on **200,000 txns** | **11 ms** | < 2,000 ms | **PASS** |
| Typed offline query (`Ask Paisa Saathi`) | **< 1 ms (0 ms)** | < 3,000 ms | **PASS** |

*Note: Real dense multi-page bank PDF benchmarks (100 statements / 1,500 pages) and peak RSS memory profiling have NOT yet been executed because real masked PDF samples have not been provided.*

## 3. Desktop UI Build
- `tsc --noEmit && vite build`: **PASS** (`299 ms`, 0 errors).

## 4. Security & Offline Audit
- `RUST_NETWORK_AUDIT`: **PASS** (0 HTTP/network/telemetry crates in `Cargo.lock`).
- `UI_EXTERNAL_URL_AUDIT`: **PASS** (0 `http://` or `https://` URLs in `apps/desktop/index.html` or `src/*`).
- SQLCipher DB file raw header check: **PASS** (does not start with `SQLite format 3\0`).
- Wrong PIN / wrong key rejection: **PASS**.
- Prompt-injection immunity (`ps-query`): **PASS**.
