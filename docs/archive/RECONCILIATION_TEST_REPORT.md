# Phase 3 — Financial Integrity & Reconciliation Test Report

> **Test Suite:** `crates/ps-reconcile/tests/adversarial_integrity.rs`
> **Execution Command:** `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline`
> **Result:** **40 passed, 0 failed** (12 adversarial reconciliation tests + 28 Phase 1–2 tests)

## 1. Adversarial Scenario Verification Matrix

| Scenario | Test Function | Expected Result (Independent Calculation) | Status |
| --- | --- | --- | --- |
| Same file uploaded 10 times | `t01_same_file_uploaded_10_times` | SHA-256 fingerprint accepts exactly `1` copy | **PASS** |
| Same statement in PDF & Excel | `t02_same_statement_pdf_and_excel` | `2` canonical rows, `2` skipped dupes, both sources retained | **PASS** |
| Overlapping periods (Apr–Jun + Jun–Sep) | `t03_overlapping_statement_periods` | `3` unique rows, net exact sum `₹33,000` (`3,300,000` paise) | **PASS** |
| Two genuine identical ₹500 withdrawals | `t04_two_genuine_identical_atm_withdrawals_preserved` | Both survive (`2` rows, `-₹1,000` exact) even after re-upload | **PASS** |
| Transfer in both accounts | `t05_transfer_appearing_in_both_accounts_counted_once` | Auto-matched `own_transfer`; income `₹50,000`, spend `₹3,000` | **PASS** |
| SIP in bank & mutual fund records | `t06_sip_in_bank_and_mutual_fund_records` | Auto-matched `sip_mutual_fund` | **PASS** |
| EMI in bank & loan records | `t07_emi_in_bank_and_loan_records` | Auto-matched `emi_loan` | **PASS** |
| FD consolidation, interest & renewal | `t08_fd_consolidation_interest_check_and_renewal` | `FD100` merged from 2 sources; exact `₹7,000` expected interest; renewal into `FD200` detected | **PASS** |
| Missing row / opening / closing mismatch | `t09_t10_t11_missing_txn_opening_and_closing_balance_mismatches` | `ClosingMismatch` (`₹2,000`), `MissingMonthGap`, `OpeningMismatch` flagged without mutating source rows | **PASS** |
| User rejects suggested match | `t12_user_rejects_suggested_match_and_decision_is_remembered` | Rejection persists across reruns; both legs remain in income/spend | **PASS** |
| Document deletion + diff preview | `t13_t14_document_deletion_preserves_shared_rows_and_diff_preview` | Shared row survives; orphan dropped; diff reports `1` added, `1` removed, `1` changed | **PASS** |
| Interrupted batch save | `t15_interrupted_batch_save_is_atomic_in_encrypted_db` | Dropped SQLCipher transaction rolls back completely (`0` partial rows) | **PASS** |

## 2. Requirements Traceability Update (Phase 3)
- **Implemented & tested in `crates/ps-reconcile`:** FR-14, FR-15, FR-16, FR-32, FR-57, FR-58, FR-59, FR-60, FR-61, FR-62, FR-63, FR-64, FR-66, FR-67, FR-68, FR-69, FR-70.
- **Partial / UI pending:** Side-by-side doubtful-match confirmation UI and Health Centre screen (scheduled for Phase 4/UI integration).
