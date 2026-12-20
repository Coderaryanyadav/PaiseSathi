# Independent Financial Correctness Audit Report

## Scope Verified Independently
All assertions in `ps-domain`, `ps-reconcile`, `ps-calc`, `ps-query`, and `ps-family` were checked against manual arithmetic:
- **Exact Precision:** Zero `f32`/`f64` used for currency anywhere in `ps-domain`, `ps-reconcile`, `ps-calc`, `ps-query`, or `ps-family`. All sums use signed 64-bit integer paise (`MoneyPaise(i64)`).
- **Net Worth (`ps-calc`):** Verified `(50,000 + 200,000 + 150,000) - 20,000 = ₹3,80,000`, with `₹99,999` `RecordKind::Estimate` properly excluded.
- **Transfers & Single Counting (`ps-reconcile`):** Verified SBI→HDFC ₹10,000 transfer excluded from external income/spending (`₹60,000` in / `₹15,000` out in E2E test).
- **Genuine Repeated Transactions (`ps-reconcile`):** Verified twin ₹500 ATM withdrawals on the same day survive re-upload as 2 rows (`-₹1,000`), never collapsed to 1 and never inflated to 4.
- **Overlapping Periods & Format Dupes:** Apr–Jun + Jun–Sep and PDF+XLSX preserve shared rows once with multiple source references.
- **Joint Accounts (`ps-family`):** Verified ₹2,00,000 joint FD across consented spouses counts once (`₹2,50,000` total, not `₹4,50,000`).
- **Bank-Filtered Query (`ps-query`):** Fixed **DEF-002** so `"show sbi bank balance"` returns strictly SBI (`₹50,000`) and `"hdfc balance"` returns `MissingData` when only an FD exists at HDFC.

## Remaining Mathematical Caveat (Medium Severity)
- **FD Compounding (`ps-reconcile/src/fd_reconcile.rs`):** `expected_simple_interest` uses simple interest (`P * r * days / 365`). Cumulative Indian bank FDs compound quarterly. Add quarterly compounding mode before certifying long-tenure cumulative FD interest-gap flags.
