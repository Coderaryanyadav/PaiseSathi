# Real-World Document Tests Report (Phase 17)

- **Tested (Synthetic Fixtures):** Bank CSVs (single/split/Dr-Cr/Hindi headers + Devanagari numerals), 1,000-row CSV, FD receipt PDF, FD interest certificate PDF, CAMS CAS CSV, Zerodha tradebook CSV, corrupt/empty PDFs, malformed XLSX, XLSX zip bomb, ZIP path traversal, XML DTD/ENTITY injection, 14-institution detection.
- **Pending (Not Yet Executed):** Authorized, masked **real-world** PDF & XLSX statements from SBI, HDFC, ICICI, Axis, Kotak, Bank of Baroda, IDFC FIRST, Canara, Union Bank, PNB, CAMS, KFintech, Zerodha, and Groww. Do **not** claim real-PDF layout certification until those samples are run through the regression corpus.
