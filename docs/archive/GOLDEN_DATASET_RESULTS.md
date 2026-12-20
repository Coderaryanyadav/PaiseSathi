# Golden Dataset & Metamorphic Verification Results (Phase 14)

- **Multi-year / multi-account E2E golden dataset (`phase6_e2e_journey.rs`):** Net worth `₹3,52,500.00` (0 paise discrepancy), bank total `₹1,75,000.00`, transfer-excluded income `₹60,000.00`, spending `₹15,000.00`.
- **Metamorphic properties verified (`phase14_golden_and_metamorphic.rs`):**
  1. Re-uploading identical statement → **0** change to row count or sum.
  2. Adding matching opposite transfer leg → **0** change to external income/spending.
  3. Adding genuine second ₹500 ATM withdrawal → total decreases by exactly **₹500.00**.
  4. INR display formatting → **0** mutation to stored `MoneyPaise`.
  5. Reversal transaction → exact cancellation (`0` paise).
  6. Deterministic rule override & undo → exact transition and restoration.
