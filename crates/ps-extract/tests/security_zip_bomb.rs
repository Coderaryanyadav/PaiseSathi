//! Tests for DEF-005 (XLSX zip-bomb guard) and DEF-006 (quarterly FD compounding).

use ps_extract::file_readers::validate_xlsx_zip_bounds;
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

#[test]
fn def005_rejects_xlsx_zip_bomb_ratio() {
    // Create an in-memory ZIP containing a 2 MiB file of zeroes (compresses down to ~2 KB → >500:1 ratio).
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("xl/worksheets/sheet1.xml", opts).unwrap();
        let zeros = vec![b'0'; 2 * 1024 * 1024];
        zw.write_all(&zeros).unwrap();
        zw.finish().unwrap();
    }
    let err = validate_xlsx_zip_bounds(&buf.into_inner()).unwrap_err();
    assert!(err.to_string().contains("compression ratio") || err.to_string().contains("zip bomb"));
}

#[test]
fn def005_allows_normal_small_xlsx_zip() {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("xl/workbook.xml", opts).unwrap();
        zw.write_all(b"<workbook/>").unwrap();
        zw.finish().unwrap();
    }
    assert!(validate_xlsx_zip_bounds(&buf.into_inner()).is_ok());
}

#[test]
fn phase13_rejects_zip_path_traversal_and_xml_entity_payloads() {
    let mut trav = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut trav);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("../evil.xml", opts).unwrap();
        zw.write_all(b"<evil/>").unwrap();
        zw.finish().unwrap();
    }
    assert!(validate_xlsx_zip_bounds(&trav.into_inner())
        .unwrap_err()
        .to_string()
        .contains("path traversal"));

    let mut xxe = Cursor::new(Vec::new());
    {
        let mut zw = zip::ZipWriter::new(&mut xxe);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("xl/workbook.xml", opts).unwrap();
        zw.write_all(b"<?xml version=\"1.0\"?><!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><x/>").unwrap();
        zw.finish().unwrap();
    }
    assert!(validate_xlsx_zip_bounds(&xxe.into_inner())
        .unwrap_err()
        .to_string()
        .contains("DTD/ENTITY"));
}

#[test]
fn phase13_detects_all_14_priority_indian_institutions() {
    use ps_extract::detect::detect_institution;
    let cases = [
        ("State Bank of India Statement", "State Bank of India"),
        ("HDFC Bank", "HDFC Bank"),
        ("ICICI Bank", "ICICI Bank"),
        ("Axis Bank", "Axis Bank"),
        ("Kotak Mahindra", "Kotak Mahindra Bank"),
        ("Bank of Baroda", "Bank of Baroda"),
        ("IDFC FIRST Bank", "IDFC FIRST Bank"),
        ("Canara Bank", "Canara Bank"),
        ("Union Bank of India", "Union Bank of India"),
        ("PNB Account", "Punjab National Bank"),
        ("CAMS CAS", "CAMS"),
        ("KFintech CAS", "KFintech"),
        ("Zerodha Tradebook", "Zerodha"),
        ("Groww Holdings", "Groww"),
    ];
    for (text, expected) in cases {
        assert_eq!(detect_institution(text, "").as_deref(), Some(expected), "failed for {text}");
    }
}
