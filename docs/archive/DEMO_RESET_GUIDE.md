# Demo Reset Guide

Run `./scripts/reset-demo.sh` to safely reset **only** the isolated demo environment:
1. Prompts for explicit `RESET` confirmation.
2. Stops the frontend dev server if running.
3. Backs up `.paisa-saathi-demo/` to `.ps-runtime/backups/demo_backup_<timestamp>`.
4. Regenerates all synthetic fixtures cleanly via `scripts/generate-demo-fixtures.py`.
5. Re-runs `demo_family_verification` to verify integrity.

**Your real user profile (`~/.paisa-saathi/`) is never touched.**
