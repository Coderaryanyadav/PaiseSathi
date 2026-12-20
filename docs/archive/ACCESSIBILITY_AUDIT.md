# Accessibility Audit (Phase 25 — Structured Expert Review)

> **Evaluation Type:** Structured expert source-code review (NOT a substitute for automated `axe-core` or real human testing).

| Criterion | Status in Code | Evidence |
| --- | --- | --- |
| Font size & scaling | **Implemented** | Default `19px`, selectable `16px` / `19px` / `22px` via `data-text-size` |
| Colour contrast | **Implemented** | `#18201c` ink on `#f7f5f0`/`#ffffff`; `#124734` primary; `@media (prefers-contrast: more)` |
| Keyboard navigation & focus rings | **Implemented** | Skip-to-content link, `3px solid #1d4f7a` focus ring on interactive elements |
| Semantic structure & form labels | **Implemented** | `<main>`, `<nav>`, `<fieldset>`/`<legend>`, explicit `htmlFor`/`id` on every input |
| Live announcements & errors | **Implemented** | `role="status" aria-live="polite"` for notices; `role="alert"` for PIN errors |
| Touch/click targets | **Implemented** | Minimum `48px` height (`52px` on mobile PIN unlock) |
| Reduced motion | **Implemented** | Zero animations + `@media (prefers-reduced-motion: reduce)` |
| Automated `axe-core` / browser check | **Pending** | `@playwright/test` + `axe-core` not yet installed |
| Real 5-senior usability pilot (KSC-1) | **Pending** | No human sessions conducted yet (**zero fabricated data**) |
