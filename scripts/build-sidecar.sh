#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX_RUNTIME_DIR="${SANDBOX_RUNTIME_DIR:-$REPO_ROOT/../sandbox-runtime}"
CLI_ENTRY="$SANDBOX_RUNTIME_DIR/src/cli.ts"

if [[ ! -f "$CLI_ENTRY" ]]; then
  echo "Error: sandbox-runtime CLI entry not found at: $CLI_ENTRY" >&2
  echo "Set SANDBOX_RUNTIME_DIR to point to your @bramvanoploo/sandbox-runtime checkout." >&2
  exit 1
fi

if ! command -v bun >/dev/null 2>&1; then
  echo "Error: bun is required to compile srt-sidecar." >&2
  exit 1
fi

if ! command -v rustc >/dev/null 2>&1; then
  echo "Error: rustc is required to detect host target triple." >&2
  exit 1
fi

TARGET_TRIPLE="$(rustc -vV | awk '/^host:/{print $2}')"
if [[ -z "$TARGET_TRIPLE" ]]; then
  echo "Error: failed to determine Rust host target triple." >&2
  exit 1
fi

RUNTIME_VERSION="$(bun -e 'console.log(require(process.argv[1]).version)' "$SANDBOX_RUNTIME_DIR/package.json" 2>/dev/null || echo "0.0.0")"
VERSION_DEFINE="process.env.SRT_EMBEDDED_VERSION=\"${RUNTIME_VERSION}\""

BINARIES_DIR="$REPO_ROOT/src-tauri/binaries"
mkdir -p "$BINARIES_DIR"

OS_NAME="$(uname -s)"
if [[ "$OS_NAME" == "Darwin" ]]; then
  for pair in "x86_64-apple-darwin bun-darwin-x64" "aarch64-apple-darwin bun-darwin-arm64"; do
    set -- $pair
    echo "Building srt-sidecar for $1 (v${RUNTIME_VERSION})..."
    bun build --compile --define "$VERSION_DEFINE" --target="$2" "$CLI_ENTRY" --outfile "$BINARIES_DIR/srt-sidecar-$1"
    chmod +x "$BINARIES_DIR/srt-sidecar-$1"
    codesign --force --sign - "$BINARIES_DIR/srt-sidecar-$1"
  done
  # The bundler expects a universal sidecar named after the target triple.
  OUT_BIN="$BINARIES_DIR/srt-sidecar-universal-apple-darwin"
  lipo -create -output "$OUT_BIN" \
    "$BINARIES_DIR/srt-sidecar-x86_64-apple-darwin" \
    "$BINARIES_DIR/srt-sidecar-aarch64-apple-darwin"
  chmod +x "$OUT_BIN"
  # bun's appended payload invalidates its signature; arm64 refuses unsigned binaries.
  codesign --force --sign - "$OUT_BIN"
else
  OUT_BIN="$BINARIES_DIR/srt-sidecar-${TARGET_TRIPLE}"
  echo "Building srt-sidecar for ${TARGET_TRIPLE} (v${RUNTIME_VERSION})..."
  bun build --compile --define "$VERSION_DEFINE" "$CLI_ENTRY" --outfile "$OUT_BIN"
  chmod +x "$OUT_BIN"
fi
if [[ "$OS_NAME" == "Linux" ]]; then
  MACHINE_ARCH="$(uname -m)"
  case "$MACHINE_ARCH" in
    x86_64)  SECCOMP_ARCH="x64" ;;
    aarch64|arm64) SECCOMP_ARCH="arm64" ;;
    *)
      echo "Error: unsupported Linux architecture for apply-seccomp: $MACHINE_ARCH" >&2
      exit 1
      ;;
  esac

  SECCOMP_SRC="$SANDBOX_RUNTIME_DIR/vendor/seccomp/${SECCOMP_ARCH}/apply-seccomp"
  if [[ ! -f "$SECCOMP_SRC" ]]; then
    echo "Error: apply-seccomp binary not found at: $SECCOMP_SRC" >&2
    exit 1
  fi

  SECCOMP_DST_DIR="$BINARIES_DIR/vendor/seccomp/${SECCOMP_ARCH}"
  mkdir -p "$SECCOMP_DST_DIR"
  cp "$SECCOMP_SRC" "$SECCOMP_DST_DIR/apply-seccomp"
  chmod +x "$SECCOMP_DST_DIR/apply-seccomp"
  echo "Copied apply-seccomp to ${SECCOMP_DST_DIR}/apply-seccomp"
fi

echo "Built: $OUT_BIN"
