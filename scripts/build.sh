#!/usr/bin/env bash
# ==============================================================================
# Paisa Saathi — Single All-in-One Build & Release Script
# ==============================================================================
# Runs offline verification, Clippy, desktop frontend production build,
# Rust --release compilation, and builds native installers (.dmg, .exe, .apk,
# .ipa) whenever their required toolchains and platform scaffolds exist.
#
# Never generates fake/empty installers.
# Never touches real user data (~/.paisa-saathi/).
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
OUT_DIR="${ROOT_DIR}/dist-releases"
REPORT_FILE="${OUT_DIR}/BUILD_REPORT.txt"
SUMS_FILE="${OUT_DIR}/SHA256SUMS.txt"

if [[ -z "${OPENSSL_DIR:-}" && -d "/opt/homebrew/opt/openssl@3" ]]; then
  export OPENSSL_DIR="/opt/homebrew/opt/openssl@3"
fi

SKIP_TESTS=0
TARGET_DMG=0
TARGET_EXE=0
TARGET_APK=0
TARGET_IPA=0
EXPLICIT_TARGET=0

for arg in "$@"; do
  case "$arg" in
    --all)        TARGET_DMG=1; TARGET_EXE=1; TARGET_APK=1; TARGET_IPA=1; EXPLICIT_TARGET=1 ;;
    --dmg)        TARGET_DMG=1; EXPLICIT_TARGET=1 ;;
    --exe)        TARGET_EXE=1; EXPLICIT_TARGET=1 ;;
    --apk)        TARGET_APK=1; EXPLICIT_TARGET=1 ;;
    --ipa)        TARGET_IPA=1; EXPLICIT_TARGET=1 ;;
    --skip-tests) SKIP_TESTS=1 ;;
    -h|--help)
      cat <<EOF
Usage: ./scripts/build.sh [--all|--dmg|--exe|--apk|--ipa] [--skip-tests]
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: ${arg}" >&2
      exit 1
      ;;
  esac
done

if [[ "$EXPLICIT_TARGET" -eq 0 ]]; then
  TARGET_DMG=1; TARGET_EXE=1; TARGET_APK=1; TARGET_IPA=1
fi

cd "$ROOT_DIR"
mkdir -p "$OUT_DIR"

HOST_OS="$(uname -s)"
HOST_ARCH="$(uname -m)"
TIMESTAMP="$(date -u '+%Y-%m-%dT%H:%M:%SZ')"

STATUS_CORE="PENDING"
STATUS_UI="PENDING"
STATUS_DMG="SKIPPED"
STATUS_EXE="SKIPPED"
STATUS_APK="SKIPPED"
STATUS_IPA="SKIPPED"

REASON_DMG=""
REASON_EXE=""
REASON_APK=""
REASON_IPA=""

log()       { printf '\n\033[1;34m==> %s\033[0m\n' "$1"; }
ok()        { printf '\033[1;32m[OK]\033[0m %s\n' "$1"; }
warn()      { printf '\033[1;33m[WARN]\033[0m %s\n' "$1"; }
fail_step() { printf '\033[1;31m[BLOCKED]\033[0m %s\n' "$1"; }

log "Paisa Saathi Build Pipeline (${HOST_OS} ${HOST_ARCH})"

# 1. Environment & fixtures
log "Step 1/5 — Checking environment & synthetic fixtures"
"${SCRIPT_DIR}/run.sh" check
if [[ ! -f "${ROOT_DIR}/test-environment/manifest.json" ]]; then
  python3 "${ROOT_DIR}/test-environment/generate-fixtures.py"
fi

# 2. Offline tests & Clippy
if [[ "$SKIP_TESTS" -eq 0 ]]; then
  log "Step 2/5 — Running offline Rust tests & Clippy"
  cargo test --workspace --offline --quiet
  cargo clippy --workspace --all-targets --offline
  ok "Tests and Clippy finished."
else
  warn "Skipping tests and Clippy (--skip-tests)."
fi

# 3. Desktop frontend production build
log "Step 3/5 — Building desktop frontend (apps/desktop/dist)"
npm --prefix apps/desktop run build
STATUS_UI="BUILT (apps/desktop/dist/)"
if command -v zip >/dev/null 2>&1; then
  rm -f "${OUT_DIR}/paisa-saathi-desktop-web-dist.zip"
  (cd "${ROOT_DIR}/apps/desktop/dist" && zip -rq "${OUT_DIR}/paisa-saathi-desktop-web-dist.zip" .)
fi
ok "Desktop web bundle built."

# 4. Rust core release build
log "Step 4/5 — Compiling Rust core workspace in --release (offline)"
cargo build --workspace --release --offline
STATUS_CORE="BUILT (target/release/)"
ok "Rust core release build completed."

# 5. Native installers (.dmg, .exe, .apk, .ipa)
log "Step 5/5 — Building native installers"

if [[ "$TARGET_DMG" -eq 1 ]]; then
  if [[ "$HOST_OS" != "Darwin" ]]; then
    STATUS_DMG="BLOCKED"
    REASON_DMG="macOS .dmg requires a macOS host (current: ${HOST_OS})."
    fail_step "macOS .dmg: ${REASON_DMG}"
  elif ! command -v cargo-tauri >/dev/null 2>&1 && ! command -v tauri >/dev/null 2>&1; then
    STATUS_DMG="BLOCKED"
    REASON_DMG="cargo-tauri CLI not installed and tauri crates are not yet in offline Cargo.lock (icons/ & build.rs are now scaffolded). Automated in .github/workflows/release-installers.yml."
    fail_step "macOS .dmg: ${REASON_DMG}"
  elif [[ ! -f "${ROOT_DIR}/apps/desktop/src-tauri/build.rs" || ! -d "${ROOT_DIR}/apps/desktop/src-tauri/icons" ]]; then
    STATUS_DMG="BLOCKED"
    REASON_DMG="apps/desktop/src-tauri is missing build.rs or icons/."
    fail_step "macOS .dmg: ${REASON_DMG}"
  else
    if (cd "${ROOT_DIR}/apps/desktop" && cargo tauri build --bundles dmg); then
      FOUND_DMG="$(find "${ROOT_DIR}/apps/desktop/src-tauri/target/release/bundle/dmg" -name '*.dmg' 2>/dev/null | head -n1 || true)"
      if [[ -n "$FOUND_DMG" ]]; then
        cp -f "$FOUND_DMG" "${OUT_DIR}/"
        STATUS_DMG="BUILT ($(basename "$FOUND_DMG"))"
        ok "macOS .dmg copied to dist-releases/"
      else
        STATUS_DMG="FAILED"
        REASON_DMG="cargo tauri build finished but no .dmg found."
      fi
    else
      STATUS_DMG="FAILED"
      REASON_DMG="cargo tauri build --bundles dmg failed."
    fi
  fi
fi

if [[ "$TARGET_EXE" -eq 1 ]]; then
  if [[ "$HOST_OS" == "MINGW"* || "$HOST_OS" == "MSYS"* || "$HOST_OS" == "CYGWIN"* ]]; then
    if command -v cargo-tauri >/dev/null 2>&1 && [[ -f "${ROOT_DIR}/apps/desktop/src-tauri/build.rs" ]]; then
      if (cd "${ROOT_DIR}/apps/desktop" && cargo tauri build --bundles nsis); then
        FOUND_EXE="$(find "${ROOT_DIR}/apps/desktop/src-tauri/target/release/bundle/nsis" -name '*.exe' 2>/dev/null | head -n1 || true)"
        if [[ -n "$FOUND_EXE" ]]; then
          cp -f "$FOUND_EXE" "${OUT_DIR}/"
          STATUS_EXE="BUILT ($(basename "$FOUND_EXE"))"
          ok "Windows .exe copied to dist-releases/"
        else
          STATUS_EXE="FAILED"
          REASON_EXE="cargo tauri build finished but no .exe found."
        fi
      else
        STATUS_EXE="FAILED"
        REASON_EXE="cargo tauri build --bundles nsis failed."
      fi
    else
      STATUS_EXE="BLOCKED"
      REASON_EXE="cargo-tauri CLI or build.rs missing."
      fail_step "Windows .exe: ${REASON_EXE}"
    fi
  else
    STATUS_EXE="BLOCKED"
    REASON_EXE="Windows .exe requires Windows host or GitHub Actions windows-latest (.github/workflows/release-installers.yml)."
    fail_step "Windows .exe: ${REASON_EXE}"
  fi
fi

if [[ "$TARGET_APK" -eq 1 ]]; then
  if [[ ! -d "${ROOT_DIR}/apps/mobile/android" ]]; then
    STATUS_APK="BLOCKED"
    REASON_APK="apps/mobile/android/ not generated locally. Automated in .github/workflows/release-installers.yml."
    fail_step "Android .apk: ${REASON_APK}"
  elif ! command -v flutter >/dev/null 2>&1; then
    STATUS_APK="BLOCKED"
    REASON_APK="flutter CLI not found."
    fail_step "Android .apk: ${REASON_APK}"
  else
    if (cd "${ROOT_DIR}/apps/mobile" && flutter build apk --release); then
      FOUND_APK="${ROOT_DIR}/apps/mobile/build/app/outputs/flutter-apk/app-release.apk"
      if [[ -f "$FOUND_APK" ]]; then
        cp -f "$FOUND_APK" "${OUT_DIR}/paisa-saathi-release.apk"
        STATUS_APK="BUILT (paisa-saathi-release.apk)"
        ok "Android .apk copied to dist-releases/"
      else
        STATUS_APK="FAILED"
        REASON_APK="flutter build apk succeeded but app-release.apk not found."
      fi
    else
      STATUS_APK="FAILED"
      REASON_APK="flutter build apk --release failed."
    fi
  fi
fi

if [[ "$TARGET_IPA" -eq 1 ]]; then
  if [[ "$HOST_OS" != "Darwin" ]]; then
    STATUS_IPA="BLOCKED"
    REASON_IPA="iOS .ipa requires macOS with Xcode."
    fail_step "iOS .ipa: ${REASON_IPA}"
  elif [[ ! -d "${ROOT_DIR}/apps/mobile/ios" ]]; then
    STATUS_IPA="BLOCKED"
    REASON_IPA="apps/mobile/ios/ not generated locally. Automated (unsigned .ipa) in .github/workflows/release-installers.yml."
    fail_step "iOS .ipa: ${REASON_IPA}"
  elif ! command -v flutter >/dev/null 2>&1 || ! command -v xcodebuild >/dev/null 2>&1; then
    STATUS_IPA="BLOCKED"
    REASON_IPA="flutter and/or xcodebuild not available."
    fail_step "iOS .ipa: ${REASON_IPA}"
  else
    if (cd "${ROOT_DIR}/apps/mobile" && flutter build ipa --release); then
      FOUND_IPA="$(find "${ROOT_DIR}/apps/mobile/build/ios/ipa" -name '*.ipa' 2>/dev/null | head -n1 || true)"
      if [[ -n "$FOUND_IPA" ]]; then
        cp -f "$FOUND_IPA" "${OUT_DIR}/"
        STATUS_IPA="BUILT ($(basename "$FOUND_IPA"))"
        ok "iOS .ipa copied to dist-releases/"
      else
        STATUS_IPA="FAILED"
        REASON_IPA="flutter build ipa finished but no .ipa found."
      fi
    else
      STATUS_IPA="FAILED"
      REASON_IPA="flutter build ipa --release failed (check Apple Developer signing)."
    fi
  fi
fi

# Checksums & report
rm -f "$SUMS_FILE"
if command -v shasum >/dev/null 2>&1; then
  (
    cd "$OUT_DIR"
    find . -maxdepth 1 -type f ! -name 'SHA256SUMS.txt' ! -name 'BUILD_REPORT.txt' | sort | while read -r f; do
      shasum -a 256 "${f#./}"
    done
  ) > "$SUMS_FILE"
fi

cat > "$REPORT_FILE" <<EOF
Paisa Saathi — Build Report
Timestamp : ${TIMESTAMP}
Host      : ${HOST_OS} ${HOST_ARCH}
OutputDir : ${OUT_DIR}

Component / Target | Status
-------------------|-------------------------------------------
Rust Core Engine   | ${STATUS_CORE}
Desktop Web Bundle | ${STATUS_UI}
macOS (.dmg)       | ${STATUS_DMG}
Windows (.exe)     | ${STATUS_EXE}
Android (.apk)     | ${STATUS_APK}
iOS (.ipa)         | ${STATUS_IPA}

Notes:
$(if [[ -n "$REASON_DMG" ]]; then echo "- macOS .dmg: ${REASON_DMG}"; fi)
$(if [[ -n "$REASON_EXE" ]]; then echo "- Windows .exe: ${REASON_EXE}"; fi)
$(if [[ -n "$REASON_APK" ]]; then echo "- Android .apk: ${REASON_APK}"; fi)
$(if [[ -n "$REASON_IPA" ]]; then echo "- iOS .ipa: ${REASON_IPA}"; fi)

Automated multi-platform builds: .github/workflows/release-installers.yml
EOF

log "Build Summary"
cat "$REPORT_FILE"
if [[ -s "$SUMS_FILE" ]]; then
  echo ""
  echo "SHA-256 Checksums:"
  cat "$SUMS_FILE"
fi
