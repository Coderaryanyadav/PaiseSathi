# Design Audit — Anti-AI-Slop Review (Phase 20)

## Issues Found in Previous UI
1. **Inline layout styles** scattered across `App.tsx` and `UploadReview.tsx` (`style={{ ... }}`).
2. **Bubbly rounded corners & pill clutter** (`12px` / `999px` badges).
3. **Missing accessibility primitives**: no skip-to-content link, `<div className="ps-setting-row">` instead of semantic `<fieldset>`/`<legend>`, unlabeled form controls inside `UploadReview.tsx` (`<label>` missing `htmlFor`).
4. **Missing `tabular-nums`** for future INR column alignment.
5. **No primary CTA inside Home empty state** — user had to look up to the header.

## Fixes Applied
- Replaced inline styles with semantic CSS classes in [styles.css](file:///Users/aryanyadav/Desktop/PROJECTS/PaisaSathi/apps/desktop/src/styles.css).
- Switched to calm, ledger-grade `8px` radius, hairline borders, underline active tabs, zero gradients/glows/animations, and `font-variant-numeric: tabular-nums`.
- Added skip-to-content link, `aria-live="polite"` status announcements, semantic `<fieldset>`/`<legend>` settings groups, and explicit `htmlFor`/`id` bindings on every form input in `UploadReview.tsx`.
- Added clear single primary CTA inside the Home empty state.
- Zero fake balances, zero fake charts, zero decorative clutter.
