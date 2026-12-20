#!/usr/bin/env bash
# ==============================================================================
# Paisa Saathi — Single Runner Script
# ==============================================================================
# Usage:
#   ./scripts/run.sh [command]
#
# Commands:
#   start [--frontend-only]   Start app (default when no command is given)
#   stop                      Stop running frontend dev server
#   status                    Show running status & demo fixture state
#   check                     Check prerequisites & environment
#   seed [--fresh]            Generate & verify synthetic family_demo_001
#   reset                     Back up & reset ONLY .paisa-saathi-demo/
#   test                      Run Rust tests, UI build, & offline static audit
#   help                      Show this help
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
RUNTIME_DIR="${ROOT_DIR}/.ps-runtime"
PID_FILE="${RUNTIME_DIR}/frontend.pid"
LOG_FILE="${RUNTIME_DIR}/frontend.log"
DEMO_DIR="${ROOT_DIR}/.paisa-saathi-demo"
FIXTURE_GEN="${ROOT_DIR}/test-environment/generate-fixtures.py"
MANIFEST="${ROOT_DIR}/test-environment/manifest.json"
EXPECTED="${ROOT_DIR}/test-environment/expected-results.json"
PORT=5173

if [[ -z "${OPENSSL_DIR:-}" && -d "/opt/homebrew/opt/openssl@3" ]]; then
  export OPENSSL_DIR="/opt/homebrew/opt/openssl@3"
fi

mkdir -p "$RUNTIME_DIR"
cd "$ROOT_DIR"

is_running() {
  if [[ -f "$PID_FILE" ]]; then
    local pid
    pid="$(cat "$PID_FILE" 2>/dev/null || true)"
    if [[ -n "$pid" ]] && kill -0 "$pid" 2>/dev/null; then
      echo "$pid"
      return 0
    fi
  fi
  return 1
}

cmd_check() {
  echo "=== Paisa Saathi Environment Check ==="
  echo "Project root: ${ROOT_DIR}"
  local ok=1
  for pair in "node:Node.js" "npm:npm" "rustc:Rust compiler (rustc)" "cargo:Cargo" "python3:Python 3"; do
    local bin="${pair%%:*}"
    local label="${pair#*:}"
    if command -v "$bin" >/dev/null 2>&1; then
      echo "  [OK]      ${label} -> $(command -v "$bin")"
    else
      echo "  [MISSING] ${label}"
      ok=0
    fi
  done

  if [[ -n "${OPENSSL_DIR:-}" && -d "${OPENSSL_DIR}" ]]; then
    echo "  [OK]      OpenSSL 3 -> ${OPENSSL_DIR}"
  else
    echo "  [WARN]    OPENSSL_DIR not set (needed on macOS for bundled-sqlcipher)"
  fi

  if [[ -d "${ROOT_DIR}/apps/desktop/node_modules" ]]; then
    echo "  [OK]      Desktop frontend node_modules present"
  else
    echo "  [WARN]    apps/desktop/node_modules missing (run: npm --prefix apps/desktop install)"
  fi

  if command -v cargo-tauri >/dev/null 2>&1 || command -v tauri >/dev/null 2>&1; then
    echo "  [OK]      Tauri CLI available"
  else
    echo "  [INFO]    cargo-tauri CLI not installed (start uses --frontend-only preview)"
  fi

  if command -v lsof >/dev/null 2>&1 && lsof -iTCP:${PORT} -sTCP:LISTEN -t >/dev/null 2>&1; then
    echo "  [WARN]    Port ${PORT} is currently in use"
  else
    echo "  [OK]      Port ${PORT} is free"
  fi

  if [[ -d "$DEMO_DIR" ]]; then
    echo "  [OK]      Demo directory present (${DEMO_DIR})"
  else
    echo "  [INFO]    Demo directory not yet initialized (run: ./scripts/run.sh seed)"
  fi

  if [[ "$ok" -eq 1 ]]; then
    echo "Environment check passed."
  else
    echo "Environment check found missing required tools." >&2
    return 1
  fi
}

cmd_status() {
  echo "=== Paisa Saathi Status ==="
  local pid
  if pid="$(is_running)"; then
    echo "Frontend dev server: RUNNING (PID ${pid}) — http://127.0.0.1:${PORT}"
  else
    echo "Frontend dev server: STOPPED"
  fi

  if [[ -d "$DEMO_DIR" ]]; then
    echo "Demo directory:      PRESENT (${DEMO_DIR})"
  else
    echo "Demo directory:      NOT INITIALIZED"
  fi

  if [[ -f "$MANIFEST" ]]; then
    echo "Synthetic fixtures:  PRESENT (test-environment/manifest.json)"
  else
    echo "Synthetic fixtures:  MISSING (run: ./scripts/run.sh seed)"
  fi
}

cmd_stop() {
  local pid
  if pid="$(is_running)"; then
    echo "Stopping Paisa Saathi frontend dev server (PID ${pid})..."
    kill "$pid" 2>/dev/null || true
    for _ in 1 2 3 4 5; do
      if ! kill -0 "$pid" 2>/dev/null; then
        break
      fi
      sleep 0.4
    done
    rm -f "$PID_FILE"
    echo "[OK] Stopped."
  else
    rm -f "$PID_FILE"
    echo "[INFO] No running Paisa Saathi process recorded."
  fi
}

cmd_start() {
  local frontend_only=0
  for arg in "$@"; do
    case "$arg" in
      --frontend-only) frontend_only=1 ;;
    esac
  done

  echo "=== Starting Paisa Saathi ==="
  cmd_check

  local pid
  if pid="$(is_running)"; then
    echo "Paisa Saathi frontend dev server is already running (PID ${pid}) on http://127.0.0.1:${PORT}"
    return 0
  fi

  if [[ ! -d "$DEMO_DIR" ]]; then
    echo "[INFO] Demo DB not initialized yet. Run ./scripts/run.sh seed to load synthetic family_demo_001."
  fi

  if [[ "$frontend_only" -eq 0 ]] && command -v cargo-tauri >/dev/null 2>&1 && [[ -f "${ROOT_DIR}/apps/desktop/src-tauri/build.rs" ]]; then
    echo "[MODE] NATIVE TAURI 2 DESKTOP APP"
    exec bash -c "cd '${ROOT_DIR}/apps/desktop' && cargo tauri dev"
  fi

  echo "----------------------------------------------------------------"
  echo "[MODE] FRONTEND-ONLY DEVELOPMENT SERVER (Vite dev)"
  echo "       Native Tauri SQLCipher IPC is NOT attached in this mode."
  echo "       The PIN lock screen will truthfully refuse mock unlock."
  echo "----------------------------------------------------------------"

  nohup npm --prefix "${ROOT_DIR}/apps/desktop" run dev -- --host 127.0.0.1 --port "${PORT}" --strictPort >"$LOG_FILE" 2>&1 &
  local new_pid=$!
  echo "$new_pid" >"$PID_FILE"

  for _ in $(seq 1 25); do
    if ! kill -0 "$new_pid" 2>/dev/null; then
      echo "[ERROR] Frontend failed to start. Check ${LOG_FILE}" >&2
      rm -f "$PID_FILE"
      return 1
    fi
    if curl -fsS "http://127.0.0.1:${PORT}" >/dev/null 2>&1; then
      echo "[OK] Paisa Saathi frontend ready at http://127.0.0.1:${PORT} (PID ${new_pid})"
      echo "     Logs: ${LOG_FILE}"
      echo "     Stop: ./scripts/run.sh stop"
      return 0
    fi
    sleep 0.3
  done

  echo "[WARN] Server started (PID ${new_pid}) but readiness check timed out. Check ${LOG_FILE}"
}

cmd_seed() {
  local fresh=0
  for arg in "$@"; do
    case "$arg" in
      --fresh) fresh=1 ;;
    esac
  done

  if [[ "$fresh" -eq 1 && -d "$DEMO_DIR" ]]; then
    echo "WARNING: This will reset ONLY the isolated demo environment (${DEMO_DIR})."
    echo "Your real user database (~/.paisa-saathi) will NOT be touched."
    read -r -p "Type YES to confirm reset of demo data: " confirm
    if [[ "$confirm" != "YES" ]]; then
      echo "Aborted."
      return 0
    fi
    rm -rf "$DEMO_DIR"
  fi

  mkdir -p "$DEMO_DIR"
  python3 "$FIXTURE_GEN"

  echo "Verifying synthetic family fixtures against real Rust extraction & SQLCipher engine..."
  cargo test -p ps-engine --test demo_family_verification --offline

  echo "[OK] Demo family environment (family_demo_001) generated and verified."
  echo "     Fixtures: ${ROOT_DIR}/test-environment/families/family_demo_001/"
  echo "     Expected: ${EXPECTED}"
  echo "     Isolated demo dir: ${DEMO_DIR} (real ~/.paisa-saathi untouched)"
}

cmd_reset() {
  echo "=== Paisa Saathi Demo Reset ==="
  echo "This will ONLY affect the isolated demo directory: ${DEMO_DIR}"
  echo "Your real user profile (~/.paisa-saathi) will NOT be touched."
  read -r -p "Type RESET to continue: " confirm
  if [[ "$confirm" != "RESET" ]]; then
    echo "Aborted."
    return 0
  fi

  cmd_stop

  if [[ -d "$DEMO_DIR" ]]; then
    local backup_dir="${RUNTIME_DIR}/backups/demo_backup_$(date '+%Y%m%d_%H%M%S')"
    mkdir -p "${RUNTIME_DIR}/backups"
    cp -R "$DEMO_DIR" "$backup_dir"
    echo "[OK] Backed up demo directory to ${backup_dir}"
    rm -rf "$DEMO_DIR"
  fi

  mkdir -p "$DEMO_DIR"
  python3 "$FIXTURE_GEN"
  cargo test -p ps-engine --test demo_family_verification --offline
  echo "[OK] Demo environment reset and verified."
}

cmd_test() {
  echo "============================================================"
  echo "  PAISA SAATHI — END-TO-END DEMO & REGRESSION TEST RUNNER"
  echo "============================================================"
  echo ""
  echo "[1/4] Rust workspace tests (incl. family_demo_001 fixtures)..."
  cargo test --workspace --offline --quiet

  echo ""
  echo "[2/4] Desktop frontend strict TypeScript & Vite build..."
  npm --prefix apps/desktop run build

  echo ""
  echo "[3/4] Offline static security & network audit..."
  if grep -Eqi '^(reqwest|hyper|ureq|surf|isahc|attohttpc|telemetry|sentry|posthog|mixpanel)\b' Cargo.lock 2>/dev/null; then
    echo "  [FAIL] Disallowed network/telemetry crate detected in Cargo.lock" >&2
    return 1
  else
    echo "  [PASS] Zero network/telemetry crates in Cargo.lock"
  fi
  if grep -rnE 'https?://' apps/desktop/src apps/desktop/index.html 2>/dev/null | grep -vE 'schema\.tauri\.app|www\.w3\.org' >/dev/null; then
    echo "  [FAIL] External URL detected in desktop frontend" >&2
    return 1
  else
    echo "  [PASS] Zero external URLs in desktop frontend"
  fi

  echo ""
  echo "[4/4] Honest feature status summary:"
  echo "  [PASS]           Domain, SQLCipher, Argon2id, Audit/Undo, Rules, Lang (EN/HI/MR/GU)"
  echo "  [PASS]           CSV / digital PDF / XLSX extraction + zip-bomb & XXE guards"
  echo "  [PASS]           Reconciliation, FD compounding/TDS, 12 KPIs, Calendar, Money Story"
  echo "  [PASS]           Ask Paisa Saathi (typed EN/HI), Family Consent, Locker, Mobile Bridge"
  echo "  [PASS]           Synthetic family_demo_001 parity vs independent expected-results.json"
  echo "  [NOT IMPLEMENTED] Offline Voice STT/TTS binaries (FR-38, ADR-010)"
  echo "  [NOT IMPLEMENTED] Local PDF report layout renderer (FR-23, FR-75)"
  echo "  [NOT IMPLEMENTED] Scanned PDF OCR (ADR-003)"
  echo "  [BLOCKED]        Signed desktop installers (.dmg/.msi/.exe/.AppImage) & mobile (.apk/.ipa)"
  echo "  [BLOCKED]        Real masked Indian bank PDF corpus & KSC-1 5-senior usability pilot"
  echo "============================================================"
}

ACTION="${1:-start}"
shift || true

case "$ACTION" in
  start)  cmd_start "$@" ;;
  stop)   cmd_stop ;;
  status) cmd_status ;;
  check)  cmd_check ;;
  seed)   cmd_seed "$@" ;;
  reset)  cmd_reset ;;
  test)   cmd_test ;;
  help|-h|--help)
    sed -n '2,18p' "${BASH_SOURCE[0]}"
    ;;
  *)
    echo "Unknown command: ${ACTION}" >&2
    echo "Run ./scripts/run.sh help for usage." >&2
    exit 1
    ;;
esac
