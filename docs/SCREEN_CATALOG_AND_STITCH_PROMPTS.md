# Paisa Saathi — Complete Screen Catalog & Google Stitch Redesign Prompts

> Source of truth: Actual implemented screens in `apps/desktop/src/App.tsx`, `apps/desktop/src/UploadReview.tsx`, `apps/desktop/src/styles.css`, and `apps/mobile/lib/`.  
> Design goal: Calm, dignified, senior-citizen-first (60–85+ years old) offline financial companion for Indian households. Zero fake figures, zero clutter, large readable text (19px default), high contrast, and plain language.

---

## 1. Global Design System (Current)
- **Palette:** Warm paper canvas (`#f7f5f0`), crisp white cards (`#ffffff`), deep forest green primary (`#124734`), dark ink (`#18201c`), secondary ink (`#435049`), calm amber notice (`#fbf3e0` / `#5f3f00`), strong focus blue (`#1d4f7a`). High Contrast mode switches to pure `#ffffff` / `#000000` with `#003d29` primary and `#0037b8` focus ring.
- **Typography:** System UI + Noto Sans + Noto Sans Devanagari, `font-variant-numeric: tabular-nums` for exact INR alignment (`₹`).
- **Text scaling:** `Normal` (`16px`), `Large` (`19px` default), `Extra Large` (`22px`).
- **Targets:** `>=48px` height on navigation and primary controls.
- **Languages:** English (`en`), हिन्दी (`hi`), मराठी (`mr`), ગુજરાતી (`gu`).
- **Trust bar:** Persistent top bar stating *"Your data stays on this device"*, view mode (`Simple View` / `Detailed View`), and live connection state (`SQLCipher connected` vs `Browser preview (no DB attached)`).

---

## 2. Screen-by-Screen Inventory (Every Current Screen)

### Screen 1 — First-Run Vault Setup (`App.tsx`)
- **Shown when:** Native Tauri desktop app launches with no initialized `keystore.json` / `paisa_saathi.db`.
- **Elements:** Privacy badge, heading (*"Paisa Saathi — Setup"*), plain explanation (*"Create your local encrypted SQLCipher vault. No cloud or internet is used."*), **Your name** input, **Create PIN (minimum 4 digits)** numeric password input, error alert region, **Create Encrypted Vault** primary button.
- **After submit:** Creates Argon2id envelope keystore + encrypted SQLCipher database + first profile, and displays a **one-time recovery key** banner with *"I saved it"* dismissal.

### Screen 2 — PIN Lock Screen (`App.tsx`)
- **Shown when:** App is locked (`Lock App` button clicked, inactivity session expiry, or app restart after setup).
- **Elements:** Privacy badge, *"Paisa Saathi is Locked"*, numeric PIN input, error alert (wrong PIN, rate-limit backoff countdown, or preview-mode refusal), **Unlock** primary button.

### Screen 3 — Home / My Money Today (`App.tsx` → `home`)
- **Header:** Brand (*"Paisa Saathi"*), active profile name, **Add Documents** primary CTA, **Lock App** secondary button.
- **Nav tabs:** `Home`, `My Money`, `Calendar`, `Reports`, `Settings`.
- **When statements exist:** 3 summary panels showing exact INR values from SQLCipher:
  1. **Net Worth** (`amount_paise` + coverage note)
  2. **Money in Bank** (`amount_paise` + coverage note)
  3. **Income vs Spending** (`In` and `Out` amounts)
- **When empty:** Friendly empty state explaining how to click **Add Documents** to upload a CSV, PDF, or Excel statement.
- **Ask Paisa Saathi card:** Full-width question input (`1fr auto`), **Ask Paisa Saathi** button, up to 4 one-tap suggested question chips, and grounded answer panel showing direct answer, data period, as-of date, and coverage note.

### Screen 4 — Add & Import Documents Drawer/Panel (`UploadReview.tsx`)
- **Triggered by:** **Add Documents** button in header or Home empty state.
- **Elements:** Header with **Close** button, drag-and-drop zone for `.csv`, `.xls`, `.xlsx`, `.pdf`, **Choose Files** button, selected file count bar, **Extract & Save to SQLCipher** primary CTA.
- **Per-file row:** Filename, file size, live status (`queued`, `imported`, `duplicate`, `needs_password`, `error`), extracted institution, account type, saved transaction count (`saved / total`), warnings (including explicit notice for non-bank docs like FD/MF/share), error message, and optional per-file PDF password input.

### Screen 5 — My Money (`App.tsx` → `my_money`)
- **Shows:** All persisted accounts with institution, masked `••••last4`, account type, latest balance (`₹`), record classification (`statement` / `entered_by_you` / `estimate` / `to_verify`), followed by up to 25 most recent transactions (`date`, `description`, `amount`).
- **Empty state:** Clear instruction to add a bank statement.

### Screen 6 — Calendar & Reminders (`App.tsx` → `calendar`)
- **Form (native mode):** Reminder title, due date (`YYYY-MM-DD`), optional amount in `₹` (parsed with exact float-free string math), **Add Reminder** button.
- **List:** Persisted SQLCipher reminders showing due date, title, amount, status (`open` / `done`), source label (*"entered by you"*), and **Mark Done / Undo** button.

### Screen 7 — Reports / Monthly Money Story (`App.tsx` → `reports`)
- **Shows:** Deterministic plain-language period summary sentences generated from real KPIs, each with its source reference tag and coverage note.

### Screen 8 — Settings (`App.tsx` → `settings`)
- **Groups (persisted to SQLCipher with Undo):**
  1. **Language:** `English`, `हिन्दी`, `मराठी`, `ગુજરાતી`
  2. **Text Size:** `Normal` (`16px`), `Large` (`19px`), `Extra Large` (`22px`)
  3. **View Mode:** `Simple View` / `Detailed View`
  4. **Contrast:** `Standard` / `High Contrast`
  5. **Undo Last Settings Change** button (appears after any preference change).

### Screen 9 — Planned / Backend-Ready Screens (Not Yet Built in Desktop UI)
- Family Profiles & Consent Manager (backend exists in `ps-family`)
- Personal Financial Locker (upload/search/view encrypted PDFs; `locker_search` IPC exists)
- Rules Editor & Impact Preview (`rules_list` / `rules_preview` IPC exist)
- Manual Add Account & Add Quick Cash Expense forms

---

## 3. Ready-to-Paste Google Stitch Prompts

### Prompt A — Master Design System + Home ("My Money Today")
> Design a calm, trustworthy, senior-citizen-first desktop financial companion app called **Paisa Saathi** for Indian households (users aged 60–85+). Aesthetic: editorial warm-paper minimalism inspired by refined print passbooks and modern banking clarity—NO flashy gradients, NO glassmorphism, NO neon, NO cluttered charts.
>
> **Colors:** Warm paper background `#F7F5F0`, crisp white surface cards `#FFFFFF`, deep forest green primary `#124734`, dark ink `#18201C`, muted green-gray body `#435049`, soft privacy strip `#E7F0EB`, calm hairline borders `#D4CFC5`. Use tabular numerals for Indian Rupee amounts (`₹11,10,450.00`).
>
> **Layout (1280×800 desktop):**
> 1. Thin top privacy bar: shield icon + *"Your data stays on this device · Encrypted locally · Offline"*.
> 2. Header: **Paisa Saathi** wordmark + active profile pill (*"Aarav Sharma"*) on left; large **Add Documents** primary button (`48px` tall) and **Lock App** outlined button on right.
> 3. Clean horizontal tab bar (`Home`, `My Money`, `Calendar`, `Reports`, `Settings`) with thick forest-green underline on active tab.
> 4. Main content (`max-width: 1040px`, generous breathing room):
>    - Hero summary strip with 3 clear, oversized cards answering: **Total Money** (`₹10,12,150`), **Money in Bank** (`₹11,10,450`), **Money Left This Month** (`₹7,65,450` / Income & Spending sub-line). Each card shows an *"As of"* date and source label (*"From bank statements"*).
>    - Calm **Ask Paisa Saathi** bar with large text input, crisp **Ask** button, and 4 friendly one-tap question chips (*"How much is in my bank?"*, *"What is due soon?"*, *"Which FDs mature next?"*, *"How much did I spend on medical?"*).
>    - Bottom 2-column row: **Upcoming Payments (next 3)** with plain checkboxes and **This Month's Summary** (3 short readable sentences in plain English).
> Minimum body font size `18px`, high contrast, obvious focus states, dignified tone suitable for respected elders.

### Prompt B — PIN Lock & First-Run Setup
> Design a calm, reassuring **PIN Lock Screen** and **First-Run Vault Setup Screen** for **Paisa Saathi**, an offline Indian senior-citizen finance app. Warm paper background `#F7F5F0`, single centered white card (`max-width: 480px`), subtle forest-green lock icon, *"Your data stays on this device"* top ribbon, large `56px` numeric PIN input with clear show/hide toggle, oversized **Unlock** button (`#124734`), gentle inline error box (never scary red walls of text), and large spacing. Include a variant for First-Run Setup displaying a highlighted printable **One-Time Recovery Key** card with an explicit *"I have written this down safely"* confirmation checkbox.

### Prompt C — Add & Review Bank Statements
> Design a senior-friendly **Add & Review Documents** workspace for **Paisa Saathi** (desktop `1280×800`). Warm paper `#F7F5F0` background, generous whitespace. Top step indicator: `1. Choose Files → 2. Check Details → 3. Saved Safely`. Large dashed dropzone supporting CSV, PDF, and Excel statements with an oversized **Choose Files** button and clear helper text (*"Bank statements, FD receipts, mutual fund statements"*). Below it, clean review cards for each file showing: filename, detected bank & account (`SBI Savings ••••4101`), number of transactions found, plain-language warning banner if a PDF needs a password (with inline password input + **Unlock File** button), and green checkmarks for duplicate protection (*"Already imported earlier — skipped so nothing is counted twice"*). Sticky bottom action bar with **Cancel** and **Save to My Records**.

### Prompt D — My Money (Accounts & Transactions)
> Design the **My Money** screen for **Paisa Saathi**, a calm offline passbook-style desktop app for senior citizens in India. Use crisp groupings (**Bank Accounts**, **Fixed Deposits**, **Mutual Funds & Shares**, **Loans & Credit Cards**) where each account row shows bank name, masked last 4 digits (`••••5202`), plain source tag (*"From statement"*), *"As of"* date, and large right-aligned INR balance in tabular numerals. Clicking an account opens a clean side/detail view showing a readable transaction ledger with generous row height (`52px`), clear `Money In` / `Money Out` labels (never color-only!), and a simple search box.

### Prompt E — Calendar, Reports & Settings
> Design three matching screens for **Paisa Saathi** in the same warm-paper `#F7F5F0` and forest-green `#124734` design system:
> 1. **Calendar:** Clean list of upcoming payments, FD maturities, EMIs, and reminders grouped by *This Week*, *This Month*, and *Next 90 Days*, with an easy inline **Add Reminder** form (only Name, Date, Amount) and **Mark Done / Undo** buttons.
> 2. **Monthly Summary (Reports):** Narrative passbook-style summary written in short, comforting sentences (*"This month you received ₹1,02,000 and spent ₹38,400. You kept ₹63,600."*), with each figure subtly clickable to see the underlying transactions, plus a calm **Data Coverage** footer.
> 3. **Settings:** Large, tactile segmented button cards for **Language** (`English`, `हिन्दी`, `मराठी`, `ગુજરાતી`), **Text Size** (`Normal`, `Large`, `Extra Large` with live preview sentence), **View Mode** (`Simple View` / `Detailed View`), and **Contrast** (`Standard` / `High Contrast`), plus an unmistakable **Undo Last Change** action.

### Prompt F — Mobile Companion (`apps/mobile`)
> Adapt **Paisa Saathi** into a clean mobile-first Flutter UI (`390×844` iOS/Android) using the exact same `#F7F5F0` paper surface, `#124734` forest green, `18px+` typography, and tabular INR numerals. Include a 4-tab bottom navigation bar (`Home`, `Money`, `Calendar`, `Settings`) with `56px` touch targets, large stacked balance cards, one-tap **Add Statement** button, and a big readable **Ask** input bar. No cramped desktop tables—use comfortable vertical passbook rows.
