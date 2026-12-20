# ADR-005: Storing Original Uploaded Statements in Locker
- **Status:** Open Product Decision (PDF Open Question #5)
- **Ambiguity:** FR-50 allows keeping uploaded statements as originals in the Locker, but originals consume most of the 300 MB per-profile limit.
- **Decision (Proposed):** Always store structured extracted rows, provenance metadata, and SHA-256 fingerprint. Offer a clear toggle ("Also keep original file in Locker", default OFF or prompted per batch) so users control disk usage. Kept originals are AES-256-GCM encrypted.
