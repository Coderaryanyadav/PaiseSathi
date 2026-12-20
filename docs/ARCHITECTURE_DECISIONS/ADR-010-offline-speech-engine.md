# ADR-010: Offline Speech Recognition Engine (Phase 1b)
- **Status:** Open Product Decision (PDF Open Question #4)
- **Decision (Proposed):** Defer engine selection to a Phase 1b spike benchmarking `whisper.cpp` (tiny/base quantized multilingual) vs. `Vosk` (small EN-IN/HI) for Hindi accuracy, <5s latency, RAM footprint, and pack size. Phase 1a ships typed EN/HI queries only.
