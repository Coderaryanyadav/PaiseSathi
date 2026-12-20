# Requirements Traceability Matrix

> **Source of Truth:** `Paisa Saathi - Requirements document FINAL.pdf` (25 pages, dated Dec 19, 2026)
> **Phase 0 Status:** Complete catalogue. **All items currently `Not implemented`.**

## 1. Business Requirements (BR-1 to BR-8)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| BR-1 | Simple, user-friendly bulk upload across asset classes | P0 | Phase 1a | FR-1–FR-8 | `ps-ingest`, `ps-extract`, `ui` | Bulk upload 3 banks + FD + MF + broker docs; errors isolated | Not implemented |
| BR-2 | Consolidate all uploaded documents across asset classes & accounts | P0 | Phase 1a | BR-1, FR-10–FR-18 | `ps-reconcile`, `ps-storage` | Golden dataset matches statements to the paisa | Not implemented |
| BR-3 | Generate consolidation report with summary & plain-language monthly summary | P0 | Phase 1a | BR-2, FR-19–FR-25 | `ps-calc`, `ps-lang`, `ui` | Report totals match source statements & Money Story | Not implemented |
| BR-4 | Track predefined common KPIs incl. FD interest & renewals | P0 | Phase 1a | BR-2, FR-27, FR-32 | `ps-calc`, `ps-reconcile` | All 12 KPIs match hand calculations; 90-day maturities shown | Not implemented |
| BR-5 | Answer NL queries (typed/spoken), predefined & custom | P0 / P1 | 1a (typed) / 1b (voice) | FR-33–FR-39 | `ps-query`, `ps-ai`, `ps-lang` | Predefined + 20 custom queries pass in EN & HI with period | Not implemented |
| BR-6 | Financial integrity: no double-counting or loss; traceable to source | P0 | Phase 1a | FR-57–FR-71 | `ps-dedup`, `ps-reconcile`, `ps-audit` | Double upload, overlap, twin ATM, cross-account, gap & undo tests | Not implemented |
| BR-7 | Everyday companion: daily snapshot & single financial calendar | P0 | Phase 1a | FR-24, FR-29–FR-31 | `ps-calc`, `ui` | Freshness/as-of shown; stale >45d flagged; reminders lifecycle | Not implemented |
| BR-8 | Separate family profiles with consent & encrypted document Locker | P1 | Phase 1b | FR-45–FR-51 | `ps-security`, `ps-storage`, `ui` | Profiles isolated; consent required; joint counted once; PIN Locker | Not implemented |

## 2. Key Success Criteria (KSC-1 to KSC-5)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| KSC-1 | Easy for senior citizens (15-min usability check) | P0 | Phase 1a | UX-1–UX-18 | `ui`, `ps-lang` | 5 seniors upload, read Home, ask 3 questions in <15m (Level 1–2) | Not implemented |
| KSC-2 | Laptop first (Win/macOS/Linux), mobile second (Android/iOS) | P0 / P2 | 1a / Phase 2 | FR-52, FR-53 | `ps-*` core, `apps/*` | Double-click desktop install; Phase 2 reuses core on mobile | Not implemented |
| KSC-3 | Zero cloud / no outbound network / encrypted on device | P0 | Phase 1a+ | NFR-1–NFR-3 | `ps-security`, `apps/*` | Network-silence test during all flows; DB/Locker unreadable w/o PIN | Not implemented |
| KSC-4 | EN & HI built in; pluggable packs (MR, GU) without code change | P0 / P1 | 1a / 1b | FR-39 | `ps-lang`, `packs/lang` | EN & HI pass; external test pack loads & passes w/o code change | Not implemented |
| KSC-5 | Configurable deterministic rules in app | P1 | Phase 1b | FR-40–FR-44 | `ps-rules`, `ui` | New rule updates matching txns & reports; undo restores state | Not implemented |

## 3. User Experience Requirements (UX-1 to UX-18)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| UX-1 | 5-section nav; persistent Add/Ask; profile switcher | P0 | Phase 1a | FR-45 (1b) | `ui` | Nav audit & E2E check from every route | Not implemented |
| UX-2 | My Money Today (Home) greeting, net worth, totals, 3 reminders, story, Ask | P0 | Phase 1a | FR-24, FR-25 | `ui`, `ps-calc` | Visual/E2E test verifies all cards, as-of date & coverage | Not implemented |
| UX-3 | My Money accounts/assets by class with value, date, source, Locker link | P0 / P1 | 1a / 1b | FR-10, FR-50 | `ui`, `ps-storage` | Account list & drill-down render provenance & Locker link | Not implemented |
| UX-4 | Financial health centre (`item to verify`, 1 next action) | P0 | Phase 1a | FR-21 | `ui`, `ps-reconcile` | Items never labelled fraud; Review/Confirm/Correct/Ignore work | Not implemented |
| UX-5 | Simple View (default) vs Detailed View | P0 | Phase 1a | — | `ui` | Default shows Simple; toggle unlocks tables/rules/audit | Not implemented |
| UX-6 | Senior accessibility (large text, contrast, spacing, read-aloud) | P0 / P1 | 1a / 1b | FR-38 | `ui`, `ps-lang` | axe-core WCAG AA+ check, ≥18px body, contrast ≥4.5:1 | Not implemented |
| UX-7 | Family-assisted workflow with plain-word change summary | P0 / P1 | 1a / 1b | FR-69 | `ui`, `ps-audit` | Bulk fix shows plain-word summary to senior profile | Not implemented |
| UX-8 | Trust & honest freshness ("latest recorded", stale limit 45d) | P0 | Phase 1a | FR-41, FR-71 | `ui`, `ps-calc` | Every figure shows source, period, label, "How worked out?" | Not implemented |
| UX-9 | Permanent "Your data stays on this device" indicator | P0 | Phase 1a | KSC-3 | `ui` | Rendered on every screen layout | Not implemented |
| UX-10 | Validated with representative senior citizens | P0 | Phase 1a | UX-1–UX-9 | QA / Research | Usability pilot sign-off against KSC-1 | Not implemented |
| UX-11 | Progressive disclosure (Levels 1, 2, 3) | P0 | Phase 1a | — | `ui` | All routes open at Level 1; Back/Home return cleanly | Not implemented |
| UX-12 | Max 6 cards & 3 reminders at Level 1 | P0 | Phase 1a | UX-11 | `ui` | Component count assertion on Home | Not implemented |
| UX-13 | One main action per screen (≥48px tall, ≥18px text) | P0 | Phase 1a | UX-6 | `ui` | Automated bounding-box & font-size check | Not implemented |
| UX-14 | Common tasks within 3 taps from Home | P0 | Phase 1a | UX-1 | `ui` | E2E tap-count test for all 6 core tasks | Not implemented |
| UX-15 | Zero setup required (defaults work out of box) | P0 | Phase 1a | — | `ps-rules`, `ui` | First-run test reaches Home without visiting Settings | Not implemented |
| UX-16 | No jargon/codes/raw errors at Level 1; last 4 digits only | P0 | Phase 1a | `ps-lang` | `ui`, `ps-lang` | Copy audit & masked account-number test | Not implemented |
| UX-17 | Calm interaction (no vanishing toasts, badges, streaks; undo) | P0 | Phase 1a | FR-69 | `ui`, `ps-audit` | Confirmation only on delete/overwrite; undo restores state | Not implemented |
| UX-18 | Simple guided upload; prompt only for exceptions one by one | P0 | Phase 1a | FR-3, FR-4 | `ui`, `ps-ingest` | Clean files save silently with 1-sentence summary | Not implemented |

## 4. Functional Requirements (FR-1 to FR-75)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| FR-1 | Upload many files (pick/drag): CSV, XLS/XLSX, PDF | P0 | Phase 1a | — | `ps-ingest` | Multi-file picker & drag-drop E2E test | Not implemented |
| FR-2 | Indian bank layouts (1-col, Dr/Cr split, DMY, EN/HI headers) | P0 | Phase 1a | FR-1 | `ps-extract`, `ps-normalize` | Golden bank fixture suite across all 3 layouts + HI headers | Not implemented |
| FR-3 | Password-protected PDF card prompt; isolate bad/empty files | P0 | Phase 1a | FR-1 | `ps-extract`, `ps-ingest` | Wrong/missing password + corrupt PDF do not abort batch | Not implemented |
| FR-4 | Review card per file (range, rows, bank, acct, type, apply-all) | P0 | Phase 1a | FR-1, FR-10 | `ui`, `ps-ingest` | Edit card fields & apply bank/acct to batch | Not implemented |
| FR-5 | Read FD receipts & FD interest certificates | P0 | Phase 1a | FR-1 | `ps-extract` | Golden FD receipt & TDS cert match to paisa | Not implemented |
| FR-6 | Read MF CAS (CAMS/KFintech) | P0 | Phase 1a | FR-1 | `ps-extract` | Golden CAS units/NAV/cost/value exact | Not implemented |
| FR-7 | Read share tradebooks & broker holdings | P0 | Phase 1a | FR-1 | `ps-extract` | Golden tradebook/holdings match qty/price/cost/value | Not implemented |
| FR-8 | Manual entry for any asset without a statement | P0 | Phase 1a | FR-10 | `ps-storage`, `ui` | Entered asset tagged `entered by you` & included in net worth | Not implemented |
| FR-9 | Quick cash spending/income entry (optional voice) | P2 | Later | FR-38 (opt) | `ps-storage`, `ui` | Cash entry separated from statement rows | Not implemented |
| FR-10 | Detect/create accounts across all 15 asset classes | P0 | Phase 1a | FR-11 | `ps-rules`, `ps-storage` | Unit test for all 15 asset classes | Not implemented |
| FR-11 | Detection order: heading → filename → row pattern (rule-driven) | P0 | Phase 1a | FR-42 | `ps-rules` | Priority precedence test | Not implemented |
| FR-12 | Mark detected type as guess until confirmed; editable anytime | P0 | Phase 1a | FR-10 | `ps-storage`, `ui` | Reclassify account without re-upload | Not implemented |
| FR-13 | Type-specific detail fields (FD/loan/MF/shares/card/insurance) | P0 | Phase 1a | FR-10 | `ps-domain`, `ui` | Form validation tests per type | Not implemented |
| FR-14 | Match own-account movements (single counting) | P0 | Phase 1a | FR-61 | `ps-reconcile` | Savings↔FD, SIP, EMI, card bill excluded from income/spend | Not implemented |
| FR-15 | Unified FD list (running/matured/closed), deduped | P0 | Phase 1a | FR-5, FR-64 | `ps-reconcile`, `ps-calc` | Receipt + statement FD listed once with correct status | Not implemented |
| FR-16 | Check FD interest received vs expected rate | P0 | Phase 1a | FR-5, FR-41 | `ps-reconcile`, `ps-calc` | Flags low/high/missing interest outside tolerance | Not implemented |
| FR-17 | Flag unexplained credits & missing linked statements | P0 | Phase 1a | FR-14 | `ps-reconcile` | Unmatched investment/EMI/card outflow flagged | Not implemented |
| FR-18 | Investment invested/withdrawn/income/value/gain/yearly return | P0 | Phase 1a | FR-6, FR-7 | `ps-calc` | Hand-verified return & XIRR/annualized test | Not implemented |
| FR-19 | Consolidation report (summary first, then accounts) | P0 | Phase 1a | FR-14–FR-18 | `ps-calc`, `ui` | Report totals match golden dataset to paisa | Not implemented |
| FR-20 | Income/spending by month/quarter/FY/CY & category (excl. transfers) | P0 | Phase 1a | FR-14, FR-40 | `ps-calc` | FY (Apr–Mar) & CY (Jan–Dec) totals verified | Not implemented |
| FR-21 | Health centre checks (plain explanation + 1 action) | P0 | Phase 1a | FR-16, FR-17, FR-66 | `ps-reconcile`, `ui` | Review/Confirm/Correct/Ignore update status & audit | Not implemented |
| FR-22 | Drill down into single account with all transactions | P0 | Phase 1a | FR-10 | `ps-storage`, `ui` | Displays full txn list with source provenance | Not implemented |
| FR-23 | Save/print consolidation report as PDF | P1 | Phase 1b | FR-19 | `ps-calc`, `ui` | Local PDF export matches on-screen report | Not implemented |
| FR-24 | My Money Today figures, as-of date, coverage, stale flag | P0 | Phase 1a | FR-19, FR-41 | `ps-calc` | Stale >45d account flagged correctly | Not implemented |
| FR-25 | Monthly Money Story (fixed templates, traceable, read-aloud, history) | P0 | Phase 1a | FR-20, FR-39 | `ps-calc`, `ps-lang` | Every sentence matches monthly report figure exactly | Not implemented |
| FR-26 | Yearly & quarterly review (net worth delta, interest/TDS) | P1 | Phase 1b | FR-5, FR-19 | `ps-calc` | FY TDS & interest summary matches certificates | Not implemented |
| FR-27 | Predefined KPIs (all 12 defined in PDF p. 11–12) | P0 | Phase 1a | FR-14–FR-20 | `ps-calc` | Each KPI matches independent hand calculation | Not implemented |
| FR-28 | Custom user-defined KPIs | P1 | Phase 1b | FR-27 | `ps-calc`, `ps-storage` | Custom medical-spend KPI updates on new upload | Not implemented |
| FR-29 | Financial Calendar (30/60/90 days; top 3 on Home) | P0 | Phase 1a | FR-30 | `ps-calc`, `ui` | Window filter tests across boundaries | Not implemented |
| FR-30 | Reminders from docs or manual entry with source | P0 | Phase 1a | FR-5, FR-13 | `ps-extract`, `ps-storage` | FD/loan/card/policy docs generate sourced reminders | Not implemented |
| FR-31 | Add/edit/repeat/dismiss/done reminders + undo + audit | P0 | Phase 1a | FR-29, FR-69 | `ps-storage`, `ps-audit` | Full lifecycle + undo restores prior state | Not implemented |
| FR-32 | Detect matured FD renewal (7-day, same bank, similar amt) | P0 | Phase 1a | FR-15 | `ps-reconcile` | Renewed, paid-out, and missing-money cases pass | Not implemented |
| FR-33 | Offline typed NL queries in EN & HI | P0 | Phase 1a | FR-36, FR-39 | `ps-query`, `ps-ai` | Queries execute with network disabled | Not implemented |
| FR-34 | Predefined one-tap common queries in each language | P0 | Phase 1a | FR-33 | `ps-lang`, `ui` | All predefined queries work in EN & HI | Not implemented |
| FR-35 | Custom queries + save as new one-tap button | P0 / P1 | 1a (ask) / 1b (save) | FR-33 | `ps-query`, `ps-storage` | 20 custom queries pass EN & HI; save persists | Not implemented |
| FR-36 | Understand dates, periods, accounts, banks, categories, amts, payees | P0 | Phase 1a | FR-39 | `ps-query`, `ps-lang` | Slot extraction unit tests EN & HI | Not implemented |
| FR-37 | Concise answer + period/as-of + understood + breakdown + chart + sources | P0 | Phase 1a | FR-33, FR-67 | `ps-query`, `ui` | Every answer links back to source rows | Not implemented |
| FR-38 | Offline voice Q&A & read-aloud (confirm transcript first) | P1 | Phase 1b | FR-33, FR-39 | `ps-lang`, `ps-ai` | Offline STT/TTS works; transcript confirmed before run | Not implemented |
| FR-39 | Data-driven language pack framework (MR, GU; completeness check) | P1 | Phase 1b | — | `ps-lang`, `packs/lang` | Test pack added as file passes w/o code change | Not implemented |
| FR-40 | Rules screen: list/add/edit/order/toggle category rules | P1 | Phase 1b | FR-44 | `ps-rules`, `ui` | Reordered/disabled rules change categorization | Not implemented |
| FR-41 | Configurable matching/check/reminder/stale/unusual thresholds | P1 | Phase 1b | FR-44 | `ps-rules`, `ui` | Changing stale days immediately updates Home | Not implemented |
| FR-42 | Configurable account-type word rules | P1 | Phase 1b | FR-11 | `ps-rules` | New bank keyword detects account w/o code change | Not implemented |
| FR-43 | Rule impact preview before save, history/undo, restore defaults | P1 | Phase 1b | FR-40, FR-69 | `ps-rules`, `ps-audit` | Preview count matches post-save affected rows | Not implemented |
| FR-44 | Deterministic rules (same data + rules = same result; no AI) | P0 / P1 | Phase 1a | — | `ps-rules` | Repeated runs produce byte-identical results | Not implemented |
| FR-45 | Separate family profiles with optional PIN | P1 | Phase 1b | `ps-security` | `ps-storage`, `ps-security` | Cross-profile SQL query returns zero leaked rows | Not implemented |
| FR-46 | Optional combined family view (joint account counted once) | P1 | Phase 1b | FR-45, FR-47 | `ps-reconcile`, `ps-calc` | Joint account summed once with both owners shown | Not implemented |
| FR-47 | Explicit revocable consent with audit trail | P1 | Phase 1b | FR-45, FR-69 | `ps-storage`, `ps-audit` | Withdrawal immediately excludes profile from view | Not implemented |
| FR-48 | Local-only encrypted family data transfer | P1 / P2 | 1b / Phase 2 | FR-54 | `ps-security`, `ps-storage` | Transfer file unreadable without passphrase | Not implemented |
| FR-49 | Encrypted Personal Financial Locker (PIN-gated) | P1 | Phase 1b | `ps-security` | `ps-security`, `ps-storage` | Raw blob unreadable on disk without PIN | Not implemented |
| FR-50 | Link Locker docs to person/institution/account/asset | P1 | Phase 1b | FR-49 | `ps-storage`, `ui` | Linked doc appears on account view | Not implemented |
| FR-51 | Offline Locker search (name, institution, type, date, text) | P1 | Phase 1b | FR-49 | `ps-storage` | 300-doc search completes in <2s | Not implemented |
| FR-52 | One double-click laptop app (Win/macOS/Linux) | P0 | Phase 1a | — | `apps/desktop` | Launch installer/bundle on target OS | Not implemented |
| FR-53 | Android & iOS app reusing core engine, rules & lang packs | P2 | Phase 2 | NFR-9 | `apps/mobile` | Mobile passes core & query suite | Not implemented |
| FR-54 | Encrypted local device-to-device transfer (no cloud) | P2 | Phase 2 | `ps-security` | `ps-security`, `ps-storage` | Round-trip transfer verified offline | Not implemented |
| FR-55 | File list by account; delete orphaned rows only; edit records | P0 | Phase 1a | FR-67 | `ps-storage`, `ui` | Shared overlap rows survive single-file delete | Not implemented |
| FR-56 | Settings (lang, text, voice, PIN, view, profiles, rules, backup/wipe) | P0 / P1 | 1a / 1b | — | `ui`, `ps-security` | Backup/restore & wipe work deterministically | Not implemented |
| FR-57 | Same-file content fingerprint dedup (SHA-256) | P0 | Phase 1a | — | `ps-dedup`, `ps-security` | Re-upload renamed identical file adds 0 rows | Not implemented |
| FR-58 | Same statement in another format dedup | P0 | Phase 1a | FR-59 | `ps-dedup` | PDF + XLSX of same period keep each row once | Not implemented |
| FR-59 | Overlapping statement period dedup | P0 | Phase 1a | FR-60 | `ps-dedup` | Apr–Jun + Jun–Sep keep Jun rows once | Not implemented |
| FR-60 | Genuine repeated identical transactions preserved | P0 | Phase 1a | — | `ps-dedup` | Two ₹500 ATM withdrawals same day stay two | Not implemented |
| FR-61 | Same money in two places linked & counted once | P0 | Phase 1a | FR-62 | `ps-reconcile` | Transfer, SIP, EMI, card bill, FD int counted once | Not implemented |
| FR-62 | Deterministic scored matching with configurable thresholds | P0 | Phase 1a | FR-41 | `ps-reconcile` | Auto-match / ask / separate bands verified | Not implemented |
| FR-63 | Side-by-side doubtful match UI; remember decision | P0 | Phase 1a | FR-62 | `ui`, `ps-reconcile` | Rejected/confirmed pair remembered on re-upload | Not implemented |
| FR-64 | Same FD/holding from two sources listed once | P0 | Phase 1a | — | `ps-reconcile` | Receipt + stmt FD merged with both sources shown | Not implemented |
| FR-65 | Detect same account under two names; offer merge | P0 | Phase 1a | — | `ps-reconcile`, `ui` | Same bank+last4 prompts merge; undoable | Not implemented |
| FR-66 | Paisa-exact balance continuity & arithmetic checks | P0 | Phase 1a | — | `ps-reconcile` | Removed row or missing month flagged w/ dates | Not implemented |
| FR-67 | Provenance tracking (file/page/row); safe source-aware delete | P0 | Phase 1a | — | `ps-storage` | Every txn opens source doc, page & row | Not implemented |
| FR-68 | Replacement/correction diff preview before saving | P0 | Phase 1a | — | `ps-reconcile`, `ui` | Added/removed/changed rows previewed before apply | Not implemented |
| FR-69 | Complete audit trail & undo | P0 | Phase 1a | — | `ps-audit` | Every mutation logged & reversible | Not implemented |
| FR-70 | All-or-nothing atomic batch commit | P0 | Phase 1a | — | `ps-storage` | Simulated crash leaves zero partial rows | Not implemented |
| FR-71 | Record kind tagging (statement, entered, estimate, verify) | P0 | Phase 1a | — | `ps-domain`, `ps-calc` | Estimates never mix into statement totals | Not implemented |
| FR-72 | Unusual activity flags (`item to verify`, never fraud) | P2 | Later | FR-41 | `ps-calc` | Flags large outlier against own baseline | Not implemented |
| FR-73 | Missing expected income flags (`item to verify`) | P2 | Later | FR-30 | `ps-calc` | Missing expected pension flagged gently | Not implemented |
| FR-74 | Retirement cash-flow planner (labelled estimates) | P2 | Later | FR-71 | `ps-calc`, `ui` | Shows editable assumptions & estimate label | Not implemented |
| FR-75 | Family emergency summary (PIN-protected local PDF) | P2 | Later | FR-49 | `ps-calc`, `ps-security` | Contains only owner-selected items; PIN-locked PDF | Not implemented |

## 5. Non-Functional Requirements (NFR-1 to NFR-12)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NFR-1 | Local-only storage/processing; zero network/telemetry | P0 | Phase 1a | — | `ps-security`, `apps/*` | Packet capture / sandbox network block test | Not implemented |
| NFR-2 | Encrypted DB & Locker; PIN lock; last-4 account digits | P0 / P1 | 1a / 1b | — | `ps-security`, `ps-storage` | Inspect DB/Locker bytes without PIN | Not implemented |
| NFR-3 | All features incl. voice work offline | P0 / P1 | 1a / 1b | NFR-1 | All | Full suite runs with airplane mode / no network | Not implemented |
| NFR-4 | No paid service required | P0 | Phase 1a | — | All | License & dependency audit | Not implemented |
| NFR-5 | Senior UX, `₹12,00,000`, `1 Apr 2025`, chosen language | P0 | Phase 1a | — | `ui`, `ps-lang` | Formatter unit tests + a11y audit | Not implemented |
| NFR-6 | Paisa-exact accuracy & auditability | P0 | Phase 1a | FR-66, FR-69 | `ps-domain`, `ps-calc` | Exact integer/decimal math tests (zero floats) | Not implemented |
| NFR-7 | Confirm deletes; isolate bad files in batch | P0 | Phase 1a | FR-3 | `ps-ingest`, `ui` | Corrupt file test + delete modal check | Not implemented |
| NFR-8 | 300 docs/300 MB; 20 statements < 1 min | P0 | Phase 1a | SC-1–SC-4 | `ps-ingest`, `ps-reconcile` | Benchmark on masked real PDFs | Not implemented |
| NFR-9 | Engine/rules/lang packs independent of UI | P0 | Phase 1a | — | `crates/ps-*` | Cargo dependency graph check (no UI crates) | Not implemented |
| NFR-10 | Automated tests across reqs, screens, languages | P0 | Phase 1a+ | — | QA | Test coverage report per release gate | Not implemented |
| NFR-11 | Profile privacy isolation without consent | P1 | Phase 1b | FR-45, FR-47 | `ps-storage`, `ps-security` | Cross-profile unauthorized read tests | Not implemented |
| NFR-12 | Honest labels (statement/entered/estimate/verify) | P0 | Phase 1a | FR-71 | `ps-domain`, `ui` | Copy & total-composition verification | Not implemented |

## 6. Scaling Requirements (SC-1 to SC-7)

| ID | Description | Priority | Target Release | Dependencies | Proposed Module | Acceptance Test | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SC-1 | Multi-core background reading w/ progress & ETA | P0 | Phase 1a | — | `ps-ingest` | UI stays responsive during 50-file batch | Not implemented |
| SC-2 | Pause/resume batch; crash-safe via fingerprints | P0 | Phase 1a | FR-57 | `ps-ingest`, `ps-storage` | Kill mid-batch, resume w/o duplicates | Not implemented |
| SC-3 | Incremental consolidation (touched records only) | P0 | Phase 1a | — | `ps-reconcile` | Batch match <10s on 200k-txn DB | Not implemented |
| SC-4 | DB indexes + scoped derived cache invalidation | P0 | Phase 1a | — | `ps-storage`, `ps-calc` | Views open <2s on 200k txns | Not implemented |
| SC-5 | Scaled review (group by account, exceptions 1-by-1) | P0 | Phase 1a | FR-4 | `ui` | 50-file batch review E2E test | Not implemented |
| SC-6 | Archive older years to encrypted local file | P1 | Phase 1b | `ps-security` | `ps-storage`, `ps-security` | Archive + restore round-trip keeps KPIs | Not implemented |
| SC-7 | Configurable capacity limits (Detailed View) | P1 | Phase 1b | — | `ps-rules`, `ui` | Updated limit enforced immediately | Not implemented |
