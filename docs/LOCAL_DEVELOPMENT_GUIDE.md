# Local Development Guide — One-Click Launcher

## Quick Commands
- **Start app (macOS double-click):** Double-click `start-paisa-saathi.command`
- **Start app (terminal):** `./scripts/start.sh` (or `./scripts/start.sh --frontend-only` when `cargo-tauri` CLI is not installed)
- **Check environment:** `./scripts/check-environment.sh`
- **Check status:** `./scripts/status.sh`
- **Stop cleanly:** `./scripts/stop.sh`
- **Generate & verify synthetic demo family:** `./scripts/seed-demo.sh`
- **Run full demo & regression test suite:** `./scripts/test-demo.sh`
- **Reset demo environment (backs up first, explicit confirmation):** `./scripts/reset-demo.sh`

## Safety Guarantee
Demo data lives strictly inside `.paisa-saathi-demo/` inside the project folder. None of these scripts ever touch your real user database (`~/.paisa-saathi/`).
