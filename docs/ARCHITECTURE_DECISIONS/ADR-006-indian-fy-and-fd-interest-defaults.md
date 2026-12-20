# ADR-006: Indian Financial Year & FD Interest Calculation Defaults
- **Status:** Open (confirm FD compounding default)
- **Ambiguity:** Requirements reference "financial year" and "expected FD interest" (FR-16) without specifying compounding/day-count conventions.
- **Decision (Proposed):** Default to Indian Financial Year (**1 Apr – 31 Mar**: Q1 Apr–Jun, Q2 Jul–Sep, Q3 Oct–Dec, Q4 Jan–Mar). Default FD compounding to **quarterly** (cumulative) or periodic simple payout (non-cumulative), with a configurable tolerance (`±2%` or `₹100` minimum band, FR-41) to avoid false alarms from Actual/365 vs 366 rounding.
