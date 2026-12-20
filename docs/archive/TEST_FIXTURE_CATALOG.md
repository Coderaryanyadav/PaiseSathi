# Test Fixture Catalog

Generated deterministically with SHA-256 checksums recorded in [manifest.json](../test-environment/manifest.json).

## `test-environment/families/family_demo_001/`
- `bank_statements/sbi_savings_4101_fy2025_26.csv` (split Debit/Credit)
- `bank_statements/sbi_savings_4101_fy2025_26.pdf` (multi-page digital PDF)
- `bank_statements/hdfc_savings_5202_fy2025_26.xlsx` (multi-sheet OOXML workbook)
- `bank_statements/icici_savings_6303_fy2025_26.csv`
- `bank_statements/axis_savings_7404_fy2025_26.csv` (Dr/Cr marker)
- `fixed_deposits/sbi_fd_receipt_1001.pdf`, `hdfc_fd_receipt_1002.pdf`
- `interest_certs/sbi_interest_cert_fy2025_26.pdf`
- `mutual_funds/cams_cas_fy2025_26.csv`
- `shares/zerodha_tradebook_fy2025_26.csv`
- `family_profile.json`

## `test-environment/edge-cases/` (18 Safe Bounded Fixtures)
1. `01_valid.pdf` — Normal digital PDF
2. `02_scanned_style_no_text.pdf` — Blank text layer → rejected cleanly (`EmptyFile`)
3. `03_multipage.pdf` — 3-page PDF
4. `04_corrupted.pdf` — Truncated/corrupt PDF → rejected cleanly (`Corrupt`)
5. `05_empty.pdf` — 0-byte PDF → rejected cleanly (`EmptyFile`)
6. `06_large_bounded.pdf` — 20-page PDF within limits
7. `07_valid.xlsx` — Valid OOXML spreadsheet
8. `08_malformed.xlsx` — Corrupt XLSX container → rejected cleanly
9. `09_unsupported.xyz` — Unsupported extension → rejected cleanly
10. `10_unusual_dates.csv` — `15-Apr-2025` & ISO dates
11. `11_missing_values.csv` — Empty amount cells → flagged `NeedsReview`
12. `12_duplicate_rows.csv` — Twin genuine ₹500 ATM withdrawals
13. `13_negative_amounts.csv` — Signed negative fee
14. `14_inconsistent_balance.csv` — Opening + credit ≠ closing
15. `15_bad_encoding.csv` — Invalid UTF-8 bytes → rejected cleanly
16. `16_reordered_columns.csv` — Non-standard column order
17. `17_ambiguous_drcr.csv` — `??` Dr/Cr marker → flagged `NeedsReview`
18. `18_bounded_zip_check.xlsx` — Safe 200 KB bounded high-compression ZIP check
