# Financial Calculation Specification (Phase 14)

- **Currency Representation:** Signed 64-bit integer paise (`MoneyPaise(i64)`, `1 INR = 100 paise`). IEEE-754 floats (`f32`/`f64`) are forbidden for authoritative monetary calculations.
- **Intermediate Precision:** `rust_decimal::Decimal` (28-digit fixed-point) for interest rates, compounding, NAVs, and share quantities.
- **Rounding Convention:** Half-up to the nearest paisa (`Decimal::round`) applied **only at final output**, never between compounding quarters.
- **Signed Convention:** Credits/inflows are positive (`> 0`), debits/outflows are negative (`< 0`). Reversals carry the opposite sign and cancel exactly to `0`.
- **Missing Values:** Remain `None` — never silently defaulted to `0`.
- **Estimate Separation:** `RecordKind::Estimate` never enters statement-backed totals (`FR-71`).
