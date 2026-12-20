# Independent Test Coverage Report

> **Command Run:** `OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline`
> **Result:** **56 passed, 0 failed** + `apps/desktop` TypeScript/Vite build **PASS**

| Crate | Automated Tests | Key Scenarios Verified |
| --- | --- | --- |
| `ps-domain` | 4 | Indian formatting, float-free `parse_inr`, `last4` masking, dates |
| `ps-security` | 4 | Argon2id keystore, recovery key, PIN rotation, AAD swap, backoff |
| `ps-storage` | 5 | SQLCipher wrong-key, migration rollback, profile isolation, triggers, undo |
| `ps-audit` | 0 (covered via `ps-storage`/`ps-engine`) | Append-only audit events & undo |
| `ps-lang` | 1 | Exact key parity across `en`, `hi`, `mr`, `gu` |
| `ps-rules` | 2 | Threshold validation, deterministic preview, account/amount override, undo, restore |
| `ps-extract` | 3 | Indian dates/Devanagari, Dr/Cr/parens amounts, exact rate bps |
| `ps-ingest` | 9 | 3 bank CSV layouts + Hindi, corrupt XLSX, FD/cert PDFs, CAMS/Zerodha, error isolation, pause/resume, 1k-row CSV |
| `ps-reconcile` | 12 | All 15 adversarial scenarios (10× dupes, PDF+XLSX, overlaps, twin ₹500 ATM, transfer/SIP/EMI, FD renewal, balance gaps, rejection memory, shared-row delete, diff, atomic rollback) |
| `ps-calc` | 5 | All 12 KPIs, Money Story, Calendar undo, Health Centre, Quick Cash, Unusual Activity, Missing Income, Retirement Estimate, Emergency Summary |
| `ps-query` | 2 | 9 EN + 9 HI predefined, 20 custom, bank filtering (`DEF-002`), ambiguous, unsupported, missing data, prompt injection |
| `ps-family` | 3 | 6-profile cap, consent grant/revoke, joint-account once, Locker encryption/search/delete, production Argon2id transfer (`DEF-001`) |
| `ps-mobile-bridge` | 3 | Mobile limits, transfer auth/integrity/schema/profile checks, desktop-mobile net-worth parity |
| `ps-engine` | 3 | Full lifecycle, 14-step E2E journey, actual 200k-txn benchmarks |
| **Total** | **56** | **All Pass** |

## Gaps in Automated Testing
- No Playwright / browser E2E or `axe-core` automated UI accessibility tests yet.
- No real masked bank `.pdf` / `.xlsx` fixtures yet.
- No Android/iOS emulator or physical device tests yet.
