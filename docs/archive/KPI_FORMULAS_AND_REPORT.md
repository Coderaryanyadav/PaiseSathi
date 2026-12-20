# Phase 4 — Predefined KPI Formulas & Verification Report

> **Module:** `crates/ps-calc` (`kpi.rs`, `calendar.rs`, `money_story.rs`, `health.rs`)
> **Test Suite:** `crates/ps-calc/tests/phase4_kpis_and_story.rs`
> **Result:** **42/42 workspace tests passing offline**

## 1. Documented KPI Formulas (Exact Integer Paise, Zero Floats)

| # | KPI | Formula | Exclusions / Honesty Rules |
| --- | --- | --- | --- |
| 1 | **Net worth** | `Sum(asset accounts) - Sum(loan + credit_card)` | Excludes `RecordKind::Estimate` (`FR-71`) |
| 2 | **Money in bank** | `Sum(savings + current)` | Latest recorded statement/manual value |
| 3 | **FDs running & maturing (90d)** | `Sum(FD + RD principal)`; secondary: maturity due within 90 days | Deduped via `ps-reconcile` |
| 4 | **FD interest received vs expected** | `received - expected` (signed gap in paise) | Uses exact `Decimal` expected interest |
| 5 | **Investments value & gain** | `Sum(MF + shares + NPS + PPF/Sukanya + EPF + bonds + gold + post office)`; `gain = value - invested` | No live prices; statement/manual only |
| 6 | **Income vs spending** | `Sum(credits)` vs `Sum(abs(debits))` | Own-account transfers & estimates excluded |
| 7 | **Spending by category** | Grouped `abs(debits)` per category; `medical` surfaced explicitly | Transfers excluded |
| 8 | **Interest income & TDS** | FY interest earned & TDS deducted | Indian FY (1 Apr – 31 Mar) |
| 9 | **Owed on loans & cards** | `Sum(abs(loan + credit_card))` | Latest recorded balance |
| 10 | **Due in next 30 days** | Count & sum of `Open` reminders inside `[today, today + 30d]` | Sourced from doc or `entered by you` |
| 11 | **Data up to date** | Count of accounts with `(today - as_of_date) <= stale_days` / total | Default `stale_days = 45` |
| 12 | **Items to look at** | Count of `Open` Financial Health Centre items | Labelled `item to verify`, never fraud |

## 2. Deterministic Monthly Money Story (`money_story.rs`)
- Built strictly from fixed templates and verified `PredefinedKpis` figures (**zero LLM**).
- Every `StorySentence` carries `linked_kpi_key` and `linked_amount` so UI drill-down links directly to the underlying figure.

## 3. Independent Hand-Calculated Verification Results
- Net worth verified: `(₹50,000 + ₹2,00,000 + ₹1,50,000) - ₹20,000 = ₹3,80,000` (₹99,999 estimate excluded).
- Income vs spending verified: `₹60,000` in, `₹20,000` out (₹10,000 own transfer excluded), `₹5,000` medical, `₹40,000` savings.
- Investment gain verified: `₹1,50,000 - ₹1,20,000 = +₹30,000`.
- FD interest gap verified: `₹6,800 - ₹7,000 = -₹200`.
- Stale freshness verified: `3 of 4` non-estimate accounts fresh (89-day-old FD flagged stale).
- Calendar windows verified: `30d = 1`, `60d = 2`, `90d = 3`, mark-done + undo restores `Open`.
