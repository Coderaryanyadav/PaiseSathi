# FD Calculation Validation Report (Phase 14)

Verified on ₹1,00,000.00 principal (`10,000,000` paise), 8.00% p.a. (`800` bps), 1 year (365 days):

| Mode | Formula | Expected (Hand) | Actual (`ps-reconcile`) | Diff |
| --- | --- | --- | --- | --- |
| `Simple` | `P × r × days / 365` | ₹8,000.00 (`800,000`) | **₹8,000.00** | 0 p |
| `Quarterly` (cumulative) | `P × ((1 + r/4)^4 - 1)` | ₹8,243.22 (`824,322`) | **₹8,243.22** | 0 p |
| `QuarterlyPayout` | `P × r × days / 365` | ₹8,000.00 (`800,000`) | **₹8,000.00** | 0 p |
| `MonthlyPayout` | `P × r × days / 365` | ₹8,000.00 (`800,000`) | **₹8,000.00** | 0 p |
| Premature closure (182d, 1% penalty) | `100,000 × 0.07 × 182 / 365` | ₹3,490.41 (`349,041`) | **₹3,490.41** | 0 p |
| Net after 10% TDS on cumulative | `8,243.22 - 824.32` | ₹7,418.90 (`741,890`) | **₹7,418.90** | 0 p |
