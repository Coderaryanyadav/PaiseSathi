# Reconciliation Correctness Report (Phase 14)

- **Total reconciliation & integrity tests:** 14 (`adversarial_integrity.rs`: 13 + `phase14_golden_and_metamorphic.rs`: 2 = **15** test functions).
- **Double-counting prevented for:** repeated files, cross-format duplicates, overlapping periods, own transfers, SIPs, EMIs, joint accounts, FD receipt + certificate duplicates.
- **Preservation guaranteed for:** genuine repeated identical withdrawals, multi-source provenance links on shared rows, rejected user match decisions, immutable `source_rows`.
- **Unexplained discrepancies:** **0**.
