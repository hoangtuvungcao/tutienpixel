#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}"
NATIVE_BUILDS=true
case "${1:-}" in
  "") ;;
  --bundles-only) NATIVE_BUILDS=false ;;
  *) printf 'Usage: %s [--bundles-only]\n' "$0" >&2; exit 2 ;;
esac

ensure_dependencies() {
  (
    cd "$1"
    if [ ! -d node_modules ]; then
      if [ -f package-lock.json ]; then
        npm ci --no-audit --no-fund
      else
        npm install --no-audit --no-fund
      fi
    fi
  )
}

echo "================================================================"
echo " 1. Building React 18 + TypeScript Frontend (Web Bundle)        "
echo "================================================================"
cd "${ROOT_DIR}/frontend"
ensure_dependencies "${ROOT_DIR}/frontend"
npm run build
node "${ROOT_DIR}/scripts/package-web.mjs"

echo "================================================================"
echo " 2. Building Release Rust Backend + PostgreSQL 16 Layer         "
echo "================================================================"
cd "${ROOT_DIR}"
CARGO_TARGET_DIR="${TARGET_DIR}" cargo build --locked --release --bin tutienpixel-server
mkdir -p "${ROOT_DIR}/dist/backend"
cp -f "${TARGET_DIR}/release/tutienpixel-server" "${ROOT_DIR}/dist/backend/tutienpixel-server"

# The backend embeds this repository's SQL seed. Catalogs,
# configuration and saves are supplied by PostgreSQL through DATABASE_URL.
# No per-file JSON catalogs or copied migration directory are needed at runtime.

echo "================================================================"
echo " 3. Packaging PC Desktop Target (Linux / Windows / Electron)    "
echo "================================================================"
node "${ROOT_DIR}/scripts/package-pc.mjs"
if [ "${NATIVE_BUILDS}" = true ]; then
  ensure_dependencies "${ROOT_DIR}/desktop"
  ( cd "${ROOT_DIR}/desktop" && npm run build:linux )
fi

echo "================================================================"
echo " 4. Packaging Mobile Target (Android / iOS Capacitor & PWA)     "
echo "================================================================"
node "${ROOT_DIR}/scripts/package-mobile.mjs"
if [ "${NATIVE_BUILDS}" = true ]; then
  export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
  ensure_dependencies "${ROOT_DIR}/mobile"
  ( cd "${ROOT_DIR}/mobile"; if [ ! -d android ]; then npx cap add android; fi; npm run android:build )
fi

echo "================================================================"
echo " WEB, BACKEND AND PLATFORM BUNDLES BUILT SUCCESSFULLY!           "
echo " - Backend Binary : ${ROOT_DIR}/dist/backend/tutienpixel-server "
echo " - Web Bundle     : ${ROOT_DIR}/web/ & ${ROOT_DIR}/dist/web/    "
echo " - PC Desktop     : ${ROOT_DIR}/dist/pc/                        "
echo " - Mobile Bundle  : ${ROOT_DIR}/dist/mobile/                    "
if [ "${NATIVE_BUILDS}" = true ]; then
  echo " - Linux AppImage : ${ROOT_DIR}/desktop/release/"
  echo " - Android APK    : ${ROOT_DIR}/mobile/android/app/build/outputs/apk/debug/app-debug.apk"
else
  echo " Native AppImage/APK builds skipped (--bundles-only)."
fi
echo " Windows installer: build separately with make build-desktop-win."
echo " iOS native builds require macOS/Xcode; see make ios-open."
echo "================================================================"
