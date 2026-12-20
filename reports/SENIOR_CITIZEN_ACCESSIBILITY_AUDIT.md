# Paisa Saathi — Senior-Citizen Accessibility Audit

> Updated: 2026-12-21  
> Evaluation type: **Structured expert code & UI review** (no human senior-citizen participant sessions have been conducted yet; zero fabricated feedback).

## Implemented Accessibility Controls
- **Text scaling:** 3 levels (`Normal`: 16px, `Large` default: 19px, `Extra Large`: 22px) via `data-text-size` on `<html>`.
- **High Contrast mode:** Persistent toggle (`data-contrast="high"`) with pure `#000000` ink on `#ffffff` surfaces, crisp `#333333`–`#000000` borders, `#003d29` primary action fill, and `#0037b8` focus ring.
- **Large targets:** Primary nav buttons and controls enforce `>=48px` height (`min-height: 48px`).
- **Keyboard & screen readers:** Skip-to-content link, semantic `<header>`, `<nav>`, `<main>`, `<fieldset>/<legend>`, `aria-current="page"`, `aria-pressed`, `role="status"` / `role="alert"`, and explicit `aria-label` on the Ask Paisa Saathi input.
- **Color-independence:** Status notices, warnings, and errors include plain text labels alongside tint/border changes.
- **Indian context:** Tabular numerals (`font-variant-numeric: tabular-nums`), exact INR formatting (`₹`), and EN/HI language switching across core navigation and empty states.

## Remaining Accessibility Gaps
- Marathi (`mr.json`) and Gujarati (`gu.json`) packs exist in `packs/lang/` with matching keys, but are not yet selectable in `App.tsx`'s Settings buttons.
- Complete WCAG 2.2 AA automated scan (`axe-core` / Playwright) and real VoiceOver screen-reader walkthrough have not yet been executed.
- KSC-1 moderated usability test with 5 representative senior citizens (target: complete upload + dashboard + 3 questions in ≤15 min without level-3 screens) is **pending**.
