# ADR-002: Exact Financial Precision — Integer Paise (`i64`) + Fixed-Point `Decimal`
- **Status:** Accepted (Phase 0 baseline)
- **Context:** NFR-6 requires paisa-exact balances and reconciliation. IEEE-754 floating-point math causes binary rounding drift.
- **Decision:** Store and sum all currency values as signed 64-bit integer paise (`i64`, `₹1.00 = 100`). Use `rust_decimal::Decimal` for rates, NAVs, share quantities, and intermediate compounding/XIRR math. Ban `f32`/`f64` in financial calculation modules.
- **Consequences:** Zero rounding errors; deterministic results across all OS/CPU architectures.
