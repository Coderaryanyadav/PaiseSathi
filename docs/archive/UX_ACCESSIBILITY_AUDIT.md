# UX & Accessibility Audit (Phase 20)

## Verified in Code
- Skip-to-content link (`ps-skip-link`) for keyboard users.
- Strong visible focus rings (`3px solid #1d4f7a`, `outline-offset: 2px`) on inputs, selects, buttons, links, and file-picker label.
- Semantic `<fieldset>` / `<legend>` radio-style choice groups with `aria-pressed`.
- Explicit `htmlFor` / `id` associations on every input in `App.tsx` and `UploadReview.tsx`.
- `role="status"` + `aria-live="polite"` for privacy & notice banners; `role="alert"` for PIN errors.
- No colour-only meaning: every notice and error displays clear text.

## Pending Validation
- Live browser visual inspection across desktop / smaller laptop / tablet resolutions and automated `axe-core` scan (not run in headless shell this turn).
- Human usability pilot with 5 representative senior citizens (KSC-1).
