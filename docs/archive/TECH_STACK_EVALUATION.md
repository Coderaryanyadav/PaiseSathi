# Technology Stack Evaluation (Phase 0)

> Evaluated specifically against **Paisa Saathi's** requirements: offline-first (KSC-3), Windows/macOS/Linux + future Android/iOS with one shared engine (KSC-2, NFR-9), exact paisa math (NFR-6), 200k txns / 300 MB scale (NFR-8), and zero paid services (NFR-4).
> **Grounded in verified local environment:** `rustc 1.100.1`, `node v26.15.0`, `flutter/dart`, `xcodebuild`, `OpenJDK 21 + Android SDK`, `tesseract` are all installed on this machine.

## 1. Desktop & Mobile Cross-Platform Framework

| Option | Win/macOS/Linux | Android/iOS Reuse | Bundle Size | Security / CSP | Offline Perf | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| **Tauri 2 + Rust Core + React/TS** | Native double-click installers | Official Tauri 2 mobile support; Rust core reused 100% unchanged | Small (~10–25 MB) | Strict CSP (`connect-src 'none'`), Rust memory safety | Excellent | **Recommended** |
| **Flutter + Dart** (installed locally) | Native desktop builds | Native Android/iOS builds; single UI codebase | Medium (~25–40 MB) | Strong, but PDF/XLSX/SQLCipher FFI still benefits from Rust | Very Good | **Strong Alternative** (can reuse Rust core via `flutter_rust_bridge` if native mobile UI is preferred in Phase 2) |
| **Electron + Node.js** | Native installers | No direct mobile path (requires rewrite) | Large (150 MB+) | Larger Chromium surface | Good (higher RAM) | **Rejected** |

**Recommendation:** **Tauri 2 + Rust Core (`crates/ps-*`) + React/TypeScript**. Because the Rust core has zero UI dependency, it also leaves the door open to pairing with Flutter later if desired — without rewriting a single line of financial logic.

## 2. Backend / Core Engine Runtime
- **Rust (`crates/ps-*`)**: Memory-safe, no GC pauses, native multi-core parallelism (`rayon`), deterministic execution, tiny runtime footprint, native compilation to desktop + iOS + Android.
- **Rejected:** Python (packaging double-click desktop installers & mobile reuse is fragile), Node.js (cannot cleanly share mobile engine, IEEE-754 float pitfalls).

## 3. Database
- **SQLite + SQLCipher (`rusqlite` with `bundled-sqlcipher`)**: ACID transactions (`FR-70`), WAL crash resilience, proven B-tree indexes for 200k transactions (`SC-4`), full-file AES-256 encryption at rest (`NFR-2`), zero server daemon, zero cost.
- **Rejected:** Plain SQLite (unencrypted), DuckDB/Postgres (heavier/unsuitable for mobile embedding or server-based).

## 4. Financial Decimal Precision
- **Primary:** Signed 64-bit integer paise (`i64`, `MoneyPaise`) — covers ±₹9.2 × 10¹⁶ paise (±₹92,000 trillion), zero rounding error, ultra-fast integer sums.
- **Secondary (rates, NAV, units, intermediate interest/XIRR):** `rust_decimal::Decimal` (28-digit fixed-point decimal).
- **Rule:** IEEE-754 floats (`f32`/`f64`) are **banned** in `ps-domain`, `ps-calc`, and `ps-reconcile` financial paths (enforced via clippy/code review).

## 5. PDF Extraction (Including Password-Protected PDFs)
- **Phase 1a target:** Digital (text-layer) PDFs + password decryption (`FR-3`).
- **Options to benchmark against real masked Indian bank PDFs in Phase 1a.2:**
  1. Pure Rust (`lopdf` + layout-aware text coordinate extractor) — easiest cross-platform build, no native library bundling.
  2. `pdfium` / `mupdf` bindings — stronger layout fidelity on complex multi-column bank/CAS PDFs, but heavier native bundling & license review needed.
- **Decision:** Start with a clean `PdfExtractor` trait and benchmark pure Rust `lopdf` first on masked synthetic/real bank PDFs; only introduce `pdfium` if table-extraction accuracy fails golden-fixture tests.

## 6. Excel & CSV Parsing
- **CSV:** Rust `csv` crate (streaming, RFC-4180, custom delimiters, BOM handling, UTF-8/Windows-1252 encoding support).
- **XLS / XLSX:** Rust `calamine` crate (pure Rust, fast streaming reader for legacy `.xls` and modern `.xlsx` common in Indian banks like HDFC/ICICI/SBI).
- **Safety:** Enforce zip-bomb expansion limits on `.xlsx` before parsing.

## 7. Offline OCR Feasibility & Scope (**Open Product Decision**)
- `tesseract` is installed on this developer machine, so local OCR is **technically feasible**.
- **Trade-offs:** Bundling Tesseract + English/Hindi traineddata adds **40–100+ MB** to the installer, increases processing time (2–10s per scanned page), and introduces character-error risk (e.g. `8` vs `3` or `₹` misreads) that conflicts with paisa-exact trust (`NFR-6`) unless every OCR row is manually verified.
- **Recommendation (ADR-003):** **Do NOT include OCR in Phase 1a.** Detect image-only/scanned PDFs cleanly and explain plainly that the PDF is a scan needing manual entry or a digital statement. Revisit OCR as a separate optional plugin/milestone after user confirmation.

## 8. Offline AI Model Options (Language Understanding Only)
- **Phase 1a:** **Deterministic lexicon + intent/slot parser** (`ps-query` + `ps-lang` JSON packs). Instant (<10 ms), 100% predictable, zero RAM overhead, works offline in EN & HI with zero model download.
- **Phase 1b+ (Optional Fallback):** Small quantized local SLM (e.g., `llama.cpp` with a 1B–3B instruct model, ~0.8–2 GB) **only** to translate tricky natural phrasing into a structured JSON intent (`{intent, period, account, category}`) — **never** to compute or write financial numbers.

## 9. Hindi Language Support (and Marathi / Gujarati Packs)
- Full Unicode / Devanagari rendering with locally bundled open-license fonts (**Noto Sans Devanagari** + **Noto Sans** — zero Google Fonts CDN requests!).
- `packs/lang/en.json` and `packs/lang/hi.json` hold all UI strings, date/number words, query keywords, answer templates, and Monthly Money Story templates (`FR-39`).
- Devanagari digit normalization (`०-९` → `0-9`) handled deterministically in `ps-query` and `ps-normalize`.
- `mr.json` and `gu.json` added in Phase 1b as pure data files verified by a schema/completeness validator.

## 10. Offline Speech Recognition Options (Phase 1b — Open Decision)
- **Option A: `whisper.cpp` (tiny/base quantized multilingual)** — better Hindi robustness on varied accents; ~75–150 MB model, slower CPU inference (must benchmark <5s target).
- **Option B: `Vosk` (small EN-IN / HI models)** — lighter (~50 MB each), fast streaming recognition, slightly lower accuracy on noisy speech.
- **Recommendation:** Defer selection to a Phase 1b benchmark spike measuring real Hindi query accuracy, latency (<5s), and pack size.

## 11. Packaging & Updates Without Compromising Offline Guarantee
- **Installers (Phase 1a, `FR-52`):** Tauri 2 produces native double-click bundles: macOS `.dmg`, Windows `.msi`/`.exe`, Linux `.AppImage`/`.deb`.
- **Zero Auto-Update Network Calls:** Because KSC-3 forbids **any** outside network connection, the app must **NOT** include an auto-updater polling GitHub/servers.
- **Updates:** Users download a new signed installer manually (verified by SHA-256 / OS code signing) and install over the existing app; versioned SQLite migrations safely upgrade local data with an automatic pre-migration encrypted backup.
