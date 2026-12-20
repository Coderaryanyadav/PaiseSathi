# ADR-009: Offline AI Boundary — Language Understanding Only
- **Status:** Accepted (Phase 0 baseline)
- **Context:** Product principles mandate AI never decides financial figures, balances, dates, or explanations.
- **Decision:** Phase 1a uses a fast, deterministic lexicon/slot query parser (`ps-query` + `ps-lang`). Any future optional local SLM (`ps-ai`, e.g. `llama.cpp` 1B–3B quantized) is restricted strictly to mapping phrasing to a typed intent struct (`QueryIntent`). Verified answers and Monthly Money Stories are always computed by `ps-calc` and rendered from fixed templates in `ps-lang`.
