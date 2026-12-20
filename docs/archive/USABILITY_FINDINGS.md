# Usability Findings (Phase 25 — Expert Review Only)

> **Honesty Statement:** No human senior-citizen participants were available during this session. All findings below are from a **structured expert review** of actual components.

1. **Strength:** Calm, warm-paper visual tone without distracting badges, animations, or jargon.
2. **Strength:** Permanent `"Your data stays on this device"` notice reinforces trust across English, Hindi, Marathi, and Gujarati.
3. **Finding (Medium):** `UploadReview.tsx` shows account type keys in lowercase English (`mutual_fund` → `mutual fund`) even when UI language is Hindi. Translate all 16 asset class labels inside `packs/lang/*.json` when binding live UI.
4. **Finding (Medium):** Desktop live data views (My Money, Calendar, Money Story, Ask Paisa Saathi) still need to render hydrated `api.ts` payloads before human pilot sessions can begin.
