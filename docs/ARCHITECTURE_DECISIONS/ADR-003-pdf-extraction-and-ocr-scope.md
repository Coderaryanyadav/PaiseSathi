# ADR-003: Digital PDF Extraction & Deferred Offline OCR Scope
- **Status:** Open Product Decision (PDF Open Questions #1 & #2)
- **Ambiguity:** Requirements mandate PDF extraction (FR-1–FR-7) but leave open whether scanned image PDFs/photos belong in Phase 1 and which Indian banks/brokers come first.
- **Decision (Proposed):** Phase 1a supports **digital (text-layer) PDFs**, CSV, and XLS/XLSX via pluggable bank-specific parsers backed by independently verified golden fixtures. Image-only/scanned PDFs are detected cleanly (empty text layer) and flagged with a plain-language message. Offline OCR (`tesseract`, locally installed) is **deferred** pending user confirmation because it adds 40–100+ MB and risks digit misreads without manual verification.
