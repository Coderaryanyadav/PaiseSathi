# Document Extraction Security Report (Phase 13)

## XLSX Security Controls Implemented (`crates/ps-extract/src/file_readers.rs`)
- Compressed file size limit: **25 MiB** (`MAX_XLSX_COMPRESSED_BYTES`)
- Total uncompressed size limit: **100 MiB** (`MAX_XLSX_EXPANDED_BYTES`)
- Compression ratio limit: **50:1** (`MAX_XLSX_COMPRESSION_RATIO`) — verified by `def005_rejects_xlsx_zip_bomb_ratio`
- ZIP entry-count limit: **2,000 entries** (`MAX_XLSX_ENTRY_COUNT`)
- ZIP path traversal rejection (`..`, `/`, `\`) — verified by `phase13_rejects_zip_path_traversal_and_xml_entity_payloads`
- XML DTD / external entity / billion-laughs rejection (`<!DOCTYPE`, `<!ENTITY`) — verified by `phase13_rejects_zip_path_traversal_and_xml_entity_payloads`
- Pure in-memory parsing (zero temporary files created on disk)

## PDF Security Controls Implemented
- File size limit: **25 MiB** (`MAX_PDF_BYTES`)
- Page-count limit (`max_pages`, default 500)
- Password decryption (`PasswordRequired`, `InvalidPassword`)
- Pure in-memory parsing (`lopdf::Document::load_mem`) — zero temp file cleanup leaks
- Pluggable `PdfTextExtractor` trait for drop-in `pdfium` upgrade if needed
