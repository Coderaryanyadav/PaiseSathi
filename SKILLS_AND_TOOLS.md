# Skills, Tools, and Environment Inventory

> **Status:** Phase 0 — Complete Environment Audit (2026-12-21)
> **Rule:** Only capabilities actually inspected and verified on this machine are listed.

## 1. Repository State & Existing Infrastructure
- **Path:** `/Users/aryanyadav/Desktop/PROJECTS/PaisaSathi`
- **Existing files (before Phase 0 docs):** `Paisa Saathi - Requirements document FINAL.pdf` (25 pages, Dec 19, 2026).
- **Existing code / configuration / tests:** None. Green-field repository.

## 2. Verified Installed Runtimes, SDKs & CLI Tools

| Category | Tool | Status / Path | Notes |
| --- | --- | --- | --- |
| Version control | `git` | FOUND (`2.54.0`, `/usr/bin/git`) | Repo not yet initialized |
| Systems / Core | `rustc` / `cargo` | FOUND (`1.100.1`, `/opt/homebrew/bin/`) | Strong candidate for portable core engine |
| Web / Tooling | `node`, `npm`, `pnpm` | FOUND (`v26.15.0`, `/opt/homebrew/bin/`) | Frontend build, tests, Tauri CLI |
| Mobile / Cross-platform | `flutter`, `dart` | FOUND (`/opt/homebrew/bin/`) | Cross-platform desktop+mobile option evaluated |
| Apple SDK | `xcodebuild`, `swift` | FOUND (`/usr/bin/`) | Required for macOS/iOS builds & signing |
| Android SDK | `java`/`javac` (OpenJDK 21), `adb`, `sqlite3` | FOUND (`~/Library/Android/sdk`) | Required for Phase 2 Android builds |
| Scripting | `python3`, `pip3` | FOUND (`3.15.3`, `/opt/homebrew/bin/`) | No PDF/Excel/test libs installed |
| Other | `go` | FOUND (`/opt/homebrew/bin/go`) | Not selected |
| OCR | `tesseract` | FOUND (`/opt/homebrew/bin/tesseract`) | Available locally for optional future OCR spike |
| PDF CLIs | `pdftotext`, `pdftoppm`, `pdfinfo`, `mutool`, `qpdf` | MISSING | Not installed |
| Gradle | `gradle` | MISSING | Projects use `./gradlew` wrapper or SDK install |
| Offline AI / Speech | `ollama`, `whisper`, `vosk-transcriber` | MISSING | None installed locally |
| Python PDF/Excel/QA | `pypdf`, `PyPDF2`, `pdfplumber`, `fitz`, `openpyxl`, `xlrd`, `pandas`, `pytesseract`, `PIL`, `pytest` | MISSING | None installed in system Python |

## 3. Available Built-in Antigravity Skills

| Skill | Relevance | Selected? | Purpose |
| --- | --- | --- | --- |
| `generative_ui` | Optional | Not yet | Visual interactive prototypes if requested |
| `run-workflow` | Optional | Not yet | Parallel fan-out across independent modules/tests later |
| `agy-customizations`, `antigravity-guide`, `automation`, `conversations`, `mcp-app-development`, `migrate-agent-settings`, `migrate-workflows`, `plugin`, `swarm_monitor`, `swarm_pane`, `theme`, `ui-plugin-navigation` | Low / Not applicable | No | IDE/agent meta-skills unrelated to Paisa Saathi runtime |

## 4. Available Agent Tools, Subagents & MCP Integrations
- **Tools used in Phase 0:** `read_file` (read all 25 pages of requirements PDF), `write_file`, `run_command` (read-only environment inspection), `search_marketplace` (read-only check), `list_plugin_accounts` (confirmed 0 connected plugin accounts).
- **MCP servers connected:** None.
- **Subagents available:** `self`, `research` (broad read-only surveys), `browser` (Phase 1a+ UI/a11y/E2E verification), `image-generator` (not needed).
- **Marketplace plugins evaluated (rejected, not installed):** `orca-security`, `clerk`, `databricks`, `stripe`, `testmu-ai` — all cloud/SaaS services violating KSC-3 (offline, zero-cloud).

## 5. Missing Capabilities & Planned Local Dependencies (Require Approval Before Phase 1)

| Capability | Planned Local Option | Manual Approval? |
| --- | --- | --- |
| Desktop + Mobile shell | Tauri 2 (or Flutter if preferred after review — see `TECH_STACK_EVALUATION.md`) | Yes |
| Encrypted DB | SQLCipher (`rusqlite` with `bundled-sqlcipher`) | Yes |
| Cryptography | `argon2`, `aes-gcm`, `sha2`, `zeroize` | Yes |
| Exact decimal math | `rust_decimal` + `i64` paise (`MoneyPaise`) | Yes |
| Document parsing | `csv`, `calamine` (XLS/XLSX), Rust PDF parser (benchmarked against real masked bank PDFs) | Yes |
| Frontend & QA | React, TypeScript, Vite, Vitest, Testing Library, Playwright + axe-core | Yes |
| Security auditing (dev-time only) | `cargo audit`, `cargo clippy`, `npm audit` | Yes |
| Offline OCR (if approved) | `tesseract` (already present on dev machine; bundling strategy TBD) | Yes |
| Offline Speech / AI (Phase 1b+) | `whisper.cpp` / `Vosk` / quantized local SLM (deferred, unbundled in Phase 1a) | Yes |

## 6. Verification Statement
No application tests, builds, or security scans were executed in Phase 0 because no application code exists yet.
