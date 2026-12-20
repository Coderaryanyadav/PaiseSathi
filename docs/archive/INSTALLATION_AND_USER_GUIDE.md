# Paisa Saathi — Developer Setup, Installation & User Guide

## 1. Running Tests & UI Locally (Developer Verification)
```bash
# 1. Run all 46 automated Rust tests offline (macOS Homebrew OpenSSL 3)
OPENSSL_DIR=/opt/homebrew/opt/openssl@3 cargo test --workspace --offline

# 2. Build & preview the accessible desktop UI locally
cd apps/desktop
npm run build
npm run preview
```

## 2. Offline Privacy Guarantee
- All financial calculations, storage, document extraction, and query answering run **100% locally on your device**.
- No cloud AI, cloud backup, telemetry, analytics, or external APIs exist anywhere in the codebase.
- Your database is encrypted with **SQLCipher (AES-256)** unlocked by your PIN via **Argon2id**.

## 3. Using Paisa Saathi (Senior-Friendly Flow)
1. **First Launch:** Set a PIN (4+ digits, 6+ recommended) and write down your **one-time recovery key** on paper. There is no cloud password reset.
2. **Everyday Home (*My Money Today*):** Check your latest recorded net worth, bank/FD/investment totals, next 3 reminders, and this month's *Monthly Money Story*. Every figure shows its "as of" date and source.
3. **Add Documents:** Click **Add Documents**, pick or drag CSV, XLS, XLSX, or PDF files. Review any guessed bank/account type and enter passwords individually for protected PDFs.
4. **Ask Paisa Saathi:** Tap any common question or type your own in **English** or **हिन्दी**. Every answer shows the period, as-of date, breakdown, and source files.
5. **Settings:** Switch Language (English / हिन्दी), Text Size (Normal / Large / Extra Large), and View Mode (Simple View default / Detailed View).
