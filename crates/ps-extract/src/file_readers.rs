//! Low-level CSV, XLS/XLSX, and PDF readers with error isolation and password handling.

use calamine::{open_workbook_auto_from_rs, Reader};
use lopdf::Document as PdfDoc;
use std::io::Cursor;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileReadError {
    #[error("password required to open PDF")]
    PasswordRequired,
    #[error("incorrect PDF password")]
    InvalidPassword,
    #[error("file is empty or contains no readable text")]
    EmptyFile,
    #[error("corrupt or unreadable file: {0}")]
    Corrupt(String),
    #[error("unsupported file extension: {0}")]
    UnsupportedExtension(String),
    #[error("PDF exceeds page limit ({pages} > {max_pages})")]
    PageLimitExceeded { pages: usize, max_pages: usize },
}

pub struct TabularData {
    pub heading_text: String,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub page_count: usize,
}

/// Read UTF-8 CSV (stripping optional BOM and skipping blank preamble lines).
pub fn read_csv(bytes: &[u8]) -> Result<TabularData, FileReadError> {
    if bytes.is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|e| FileReadError::Corrupt(format!("invalid UTF-8 CSV: {e}")))?
        .trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return Err(FileReadError::EmptyFile);
    }

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| FileReadError::Corrupt(format!("CSV parse error: {e}")))?;
        all_rows.push(rec.iter().map(|s| s.trim().to_string()).collect());
    }
    split_preamble_and_table(all_rows, 1)
}

/// Maximum compressed `.xlsx` file size allowed (25 MiB).
pub const MAX_XLSX_COMPRESSED_BYTES: u64 = 25 * 1024 * 1024;
/// Maximum total uncompressed size allowed inside an `.xlsx` ZIP archive (100 MiB).
pub const MAX_XLSX_EXPANDED_BYTES: u64 = 100 * 1024 * 1024;
/// Maximum allowed uncompressed-to-compressed expansion ratio (50:1) to stop zip bombs.
pub const MAX_XLSX_COMPRESSION_RATIO: u64 = 50;
/// Maximum number of entries allowed inside an `.xlsx` ZIP archive.
pub const MAX_XLSX_ENTRY_COUNT: usize = 2_000;
/// Maximum PDF file size allowed in memory (25 MiB).
pub const MAX_PDF_BYTES: usize = 25 * 1024 * 1024;

/// Pluggable digital PDF text-extraction backend (allows swapping `lopdf` for
/// bundled offline `pdfium` later without changing any caller).
pub trait PdfTextExtractor: Send + Sync {
    fn extract_pages(
        &self,
        bytes: &[u8],
        password: Option<&str>,
        max_pages: usize,
    ) -> Result<(String, usize), FileReadError>;
}

/// Default pure-Rust PDF extractor powered by `lopdf`.
pub struct LopdfExtractor;

impl PdfTextExtractor for LopdfExtractor {
    fn extract_pages(
        &self,
        bytes: &[u8],
        password: Option<&str>,
        max_pages: usize,
    ) -> Result<(String, usize), FileReadError> {
        read_pdf_text(bytes, password, max_pages)
    }
}

/// Inspect `.xlsx` ZIP metadata before passing bytes to `calamine` to block zip bombs,
/// entry-count abuse, path traversal, and XML entity expansion payloads (DEF-005).
pub fn validate_xlsx_zip_bounds(bytes: &[u8]) -> Result<(), FileReadError> {
    if bytes.len() as u64 > MAX_XLSX_COMPRESSED_BYTES {
        return Err(FileReadError::Corrupt(format!(
            "spreadsheet exceeds compressed size limit ({} MB)",
            MAX_XLSX_COMPRESSED_BYTES / (1024 * 1024)
        )));
    }
    // Only validate ZIP-based modern Office archives (PK\x03\x04); legacy OLE2 `.xls` is skipped.
    if !bytes.starts_with(b"PK\x03\x04") {
        return Ok(());
    }
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| FileReadError::Corrupt(format!("invalid XLSX zip container: {e}")))?;

    if archive.len() > MAX_XLSX_ENTRY_COUNT {
        return Err(FileReadError::Corrupt(format!(
            "spreadsheet exceeds entry-count limit ({MAX_XLSX_ENTRY_COUNT})"
        )));
    }

    let mut total_uncompressed: u64 = 0;
    let compressed_len = (bytes.len() as u64).max(1);

    for i in 0..archive.len() {
        let entry_name = {
            let entry = archive
                .by_index_raw(i)
                .map_err(|e| FileReadError::Corrupt(format!("invalid XLSX zip entry: {e}")))?;
            total_uncompressed = total_uncompressed.saturating_add(entry.size());
            if total_uncompressed > MAX_XLSX_EXPANDED_BYTES {
                return Err(FileReadError::Corrupt(format!(
                    "spreadsheet exceeds maximum expanded size ({} MB limit)",
                    MAX_XLSX_EXPANDED_BYTES / (1024 * 1024)
                )));
            }
            entry
                .name()
                .map_err(|e| FileReadError::Corrupt(format!("invalid XLSX zip entry name: {e}")))?
                .to_string()
        };

        if entry_name.contains("..") || entry_name.starts_with('/') || entry_name.contains('\\') {
            return Err(FileReadError::Corrupt(
                "spreadsheet rejected: unsafe ZIP entry path traversal detected".into(),
            ));
        }

        // Inspect XML entries for DTD / external entity / billion-laughs payloads.
        if entry_name.ends_with(".xml") || entry_name.ends_with(".rels") {
            let mut xml = archive
                .by_index(i)
                .map_err(|e| FileReadError::Corrupt(format!("invalid XML entry: {e}")))?;
            let mut prefix = vec![0u8; 4096];
            let n = std::io::Read::read(&mut xml, &mut prefix).unwrap_or(0);
            let head = String::from_utf8_lossy(&prefix[..n]).to_lowercase();
            if head.contains("<!doctype") || head.contains("<!entity") {
                return Err(FileReadError::Corrupt(
                    "spreadsheet rejected: forbidden XML DTD/ENTITY declaration detected".into(),
                ));
            }
        }
    }

    if total_uncompressed > compressed_len.saturating_mul(MAX_XLSX_COMPRESSION_RATIO)
        && total_uncompressed > 1024 * 1024
    {
        return Err(FileReadError::Corrupt(
            "spreadsheet rejected: suspicious compression ratio (possible zip bomb)".into(),
        ));
    }
    Ok(())
}

/// Read XLS / XLSX using `calamine` entirely in memory (no temp files on disk).
pub fn read_spreadsheet(bytes: &[u8]) -> Result<TabularData, FileReadError> {
    if bytes.is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    validate_xlsx_zip_bounds(bytes)?;
    let cursor = Cursor::new(bytes);
    let mut wb = open_workbook_auto_from_rs(cursor)
        .map_err(|e| FileReadError::Corrupt(format!("spreadsheet open error: {e}")))?;
    let names = wb.sheet_names().to_vec();
    let first = names.first().ok_or(FileReadError::EmptyFile)?;
    let range = wb
        .worksheet_range(first)
        .map_err(|e| FileReadError::Corrupt(format!("worksheet read error: {e}")))?;

    let all_rows: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(|cell| cell.to_string().trim().to_string()).collect())
        .collect();
    split_preamble_and_table(all_rows, names.len().max(1))
}

/// Read digital (text-layer) PDF pages using `lopdf`, supporting user passwords.
pub fn read_pdf_text(
    bytes: &[u8],
    password: Option<&str>,
    max_pages: usize,
) -> Result<(String, usize), FileReadError> {
    if bytes.is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    if bytes.len() > MAX_PDF_BYTES {
        return Err(FileReadError::Corrupt(format!(
            "PDF exceeds maximum size limit ({} MB)",
            MAX_PDF_BYTES / (1024 * 1024)
        )));
    }
    let mut doc = PdfDoc::load_mem(bytes)
        .map_err(|e| FileReadError::Corrupt(format!("PDF load error: {e}")))?;

    if doc.is_encrypted() {
        let pw = password.ok_or(FileReadError::PasswordRequired)?;
        doc.decrypt(pw).map_err(|_| FileReadError::InvalidPassword)?;
    }

    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    if pages.len() > max_pages {
        return Err(FileReadError::PageLimitExceeded {
            pages: pages.len(),
            max_pages,
        });
    }

    let page_nums: Vec<u32> = pages.keys().copied().collect();
    let mut lines = Vec::new();
    for pnum in &page_nums {
        if let Some(&pid) = pages.get(pnum) {
            if let Ok(content) = doc.get_page_content(pid) {
                if let Ok(decoded) = lopdf::content::Content::decode(&content) {
                    let mut current = String::new();
                    for op in decoded.operations {
                        match op.operator.as_str() {
                            "Tj" => {
                                for operand in op.operands {
                                    if let Ok(bytes) = operand.as_str() {
                                        current.push_str(&String::from_utf8_lossy(bytes));
                                    }
                                }
                            }
                            "TJ" => {
                                for operand in op.operands {
                                    if let Ok(arr) = operand.as_array() {
                                        for item in arr {
                                            if let Ok(bytes) = item.as_str() {
                                                current.push_str(&String::from_utf8_lossy(bytes));
                                            }
                                        }
                                    }
                                }
                            }
                            "T*" | "Td" | "TD" | "ET" => {
                                let t = current.trim();
                                if !t.is_empty() {
                                    lines.push(t.to_string());
                                }
                                current.clear();
                            }
                            _ => {}
                        }
                    }
                    let t = current.trim();
                    if !t.is_empty() {
                        lines.push(t.to_string());
                    }
                }
            }
        }
    }
    let text = if !lines.is_empty() {
        lines.join("\n")
    } else {
        doc.extract_text(&page_nums)
            .map_err(|e| FileReadError::Corrupt(format!("PDF text extraction error: {e}")))?
    };
    if text.trim().is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    Ok((text, pages.len()))
}

fn split_preamble_and_table(all_rows: Vec<Vec<String>>, page_count: usize) -> Result<TabularData, FileReadError> {
    if all_rows.is_empty() {
        return Err(FileReadError::EmptyFile);
    }
    // Locate the first row with >= 2 non-empty cells that looks like a header row.
    let mut header_idx = 0usize;
    for (idx, row) in all_rows.iter().enumerate() {
        let non_empty = row.iter().filter(|c| !c.is_empty()).count();
        if non_empty >= 2 {
            header_idx = idx;
            break;
        }
    }
    let heading_text = all_rows[..header_idx]
        .iter()
        .map(|r| r.join(" "))
        .collect::<Vec<_>>()
        .join("\n");
    let headers = all_rows[header_idx].clone();
    let rows = all_rows[header_idx + 1..].to_vec();
    Ok(TabularData {
        heading_text,
        headers,
        rows,
        page_count,
    })
}
