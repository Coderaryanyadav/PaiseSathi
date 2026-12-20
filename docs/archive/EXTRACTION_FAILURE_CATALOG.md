# Extraction Failure Catalog (Phase 13)

| Failure Mode | Detection | Safe Behaviour | Tested? |
| --- | --- | --- | --- |
| Encrypted PDF, no password | `doc.is_encrypted()` | Returns `PasswordRequired`, pauses only that file | Implemented |
| Encrypted PDF, wrong password | `doc.decrypt(pw)` fails | Returns `InvalidPassword`, prompts again | Implemented |
| Scanned image-only PDF | Empty extracted text layer | Returns `EmptyFile` (never guesses OCR) | **Yes** |
| Corrupt / truncated PDF | `PdfDoc::load_mem` error | Returns `Corrupt`, batch continues | **Yes** |
| Oversized PDF (>25 MiB) | `bytes.len() > MAX_PDF_BYTES` | Rejected before parsing | Implemented |
| XLSX zip bomb (>50:1 / >100 MB) | `validate_xlsx_zip_bounds` | Rejected before `calamine` opens archive | **Yes** |
| XLSX path traversal entry | Entry contains `..`, `/`, or `\` | Rejected before `calamine` | **Yes** |
| XLSX DTD / XXE entity | Scans XML entry header | Rejected before `calamine` | **Yes** |
| Ambiguous Dr/Cr marker | Unknown marker string | Row flagged `NeedsReview` + warning (never guesses sign) | **Yes** |
| Missing amount/date columns | Header map check | Emits explicit warning (never fabricates zero) | **Yes** |
| Malformed spreadsheet | `open_workbook_auto_from_rs` error | Rejected cleanly, batch continues | **Yes** |
