# Document Extraction Architecture & Supported-Format Matrix

> **Phase 2 Status:** Modular offline readers implemented in `crates/ps-extract` and batch queue in `crates/ps-ingest`.
> **Honesty Rule:** Only layouts verified by automated tests are marked `Tested (Synthetic)`. Real masked bank/RTA/broker PDFs have **not yet been supplied or benchmarked**.

## 1. Pipeline & Provenance Model

Every uploaded file moves through:
1. **Batch validation (`ps-ingest`):** Checks `max_files_per_batch` (50), `max_batch_mb` (100 MB), `max_file_mb` (25 MB), and `max_pages_per_file` (500).
2. **SHA-256 fingerprint (`ps-security`):** Exact duplicate files are skipped immediately without re-parsing (`FR-57`).
3. **Isolated extraction (`ps-extract`):** Wrapped in `catch_unwind` + typed `Result`. One damaged, empty, or password-protected file never stops other files in the batch (`NFR-7`, `FR-3`).
4. **Detection (`detect.rs`):** Priority order: **heading text → filename → header/row pattern** (`FR-11`). Always sets `account_type_is_guess = true` until confirmed (`FR-12`).
5. **Normalized output (`model.rs`):** Every extracted record carries `SourceProvenance`:
   - `document_name`
   - `page_num`
   - `row_num`
   - `original_text`
   - `confidence_bps` (`0..=10000`)
   - `validation_status` (`valid` | `warning` | `needs_review`)
   - Missing fields stay `None` — values are **never** silently invented.

## 2. Supported-Format Matrix

| Document Type | File Formats | Layout / Features | Status | Notes |
| --- | --- | --- | --- | --- |
| Bank statement | CSV | Separate Debit & Credit columns, opening/closing balance, running balance, ref no | **Tested (Synthetic)** | `bank_csv_separate_debit_credit_columns` |
| Bank statement | CSV | Single amount column + `Dr/Cr` marker, negative values, ambiguity warning | **Tested (Synthetic)** | `bank_csv_single_amount_and_drcr_marker_and_ambiguity` |
| Bank statement | CSV | Hindi column headers + Devanagari numerals (`०-९`) | **Tested (Synthetic)** | `bank_csv_hindi_headers_and_devanagari_digits` |
| Bank statement | CSV | Large 1,000-row statement | **Tested (Synthetic)** | `large_csv_parses_1000_rows_accurately` |
| Bank statement | XLS / XLSX | `calamine 0.40` in-memory reader; corrupt XLSX rejected cleanly | **Compiled & negative-tested** | Real bank `.xls`/`.xlsx` fixtures pending |
| FD receipt | PDF (digital text) | FD number, institution, principal, rate (bps), start/maturity dates, maturity amount, payout | **Tested (Synthetic)** | `fd_receipt_and_interest_certificate_pdf` |
| FD interest certificate | PDF (digital text) | Institution, financial year, interest, TDS | **Tested (Synthetic)** | `fd_receipt_and_interest_certificate_pdf` |
| Mutual fund CAS (CAMS / KFintech) | CSV | Scheme, purchase/redemption/dividend/holding, units, NAV, cost, market value | **Tested (Synthetic)** | `mutual_fund_cas_and_share_tradebook` |
| Share tradebook / holdings | CSV | Symbol, buy/sell/holding, date, qty, price, order/ref ID | **Tested (Synthetic)** | `mutual_fund_cas_and_share_tradebook` |
| Password-protected PDF | PDF | Detects encryption (`PasswordRequired`), decrypts with user password (`InvalidPassword` on mismatch) | **Implemented (unit-ready)** | Requires real/external encrypted PDF fixture test |
| Scanned image PDF (OCR) | PDF | Empty text layer rejected with `EmptyFile` | **Out of scope for Phase 2** | See `ADR-003` (Open Product Decision) |

## 3. Not Yet Tested on Real Masked Statements
Specific institution statement quirks (multi-line narrations, complex merged cells, encrypted CAS PDFs from CAMS/KFintech, Zerodha/ICICI Direct/HDFC/SBI real PDF tables) are **not claimed as supported** until verified against real masked samples provided by the user.

## 4. Phase 3 Boundary
No financial reconciliation, cross-account transfer linking, overlapping-period merging, or balance-gap flagging is performed in Phase 2. Those belong strictly to **Phase 3**.
