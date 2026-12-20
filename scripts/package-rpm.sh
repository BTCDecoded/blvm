#!/bin/bash
# Build an RPM with the Fedora architecture tag (x86_64 or aarch64).
# alien converts an arm64 .deb to arch=arm64, which Fedora and RHEL reject.
# cargo-generate-rpm reads Version from Cargo.toml and rejects hyphens, so
# 0.3.0-rc.8 is packaged as 0.3.0~rc.8.
# Usage: package-rpm.sh <semver> <x86_64|aarch64> [binary]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMONS_DIR="$(dirname "$SCRIPT_DIR")"
VERSION="${1:?}"
RPM_ARCH="${2:?}"
BIN_PATH="${3:-}"

if [ "$RPM_ARCH" != "x86_64" ] && [ "$RPM_ARCH" != "aarch64" ]; then
  echo "ERROR: rpm arch must be x86_64 or aarch64" >&2
  exit 1
fi

if [ "$RPM_ARCH" = "x86_64" ]; then
  DEFAULT_BIN="${COMMONS_DIR}/target/release/blvm"
else
  DEFAULT_BIN="${COMMONS_DIR}/target/aarch64-unknown-linux-gnu/release/blvm"
fi
BIN_PATH="${BIN_PATH:-$DEFAULT_BIN}"

if [ ! -f "$BIN_PATH" ]; then
  echo "ERROR: binary not found at ${BIN_PATH}" >&2
  exit 1
fi

if ! command -v cargo-generate-rpm >/dev/null 2>&1; then
  cargo install cargo-generate-rpm --locked
fi

# generate-rpm packages the binary named in Cargo.toml assets.
mkdir -p "${COMMONS_DIR}/target/release"
HOST_BIN="${COMMONS_DIR}/target/release/blvm"
SAVED_BIN=""
if [ -f "$HOST_BIN" ] && [ "$BIN_PATH" != "$HOST_BIN" ]; then
  SAVED_BIN="$(mktemp)"
  cp -f "$HOST_BIN" "$SAVED_BIN"
fi
if [ "$BIN_PATH" != "$HOST_BIN" ]; then
  cp -f "$BIN_PATH" "$HOST_BIN"
  chmod +x "$HOST_BIN"
fi

RPM_VERSION="${VERSION//-/\~}"
ORIG_CARGO="$(mktemp)"
cp -f "${COMMONS_DIR}/Cargo.toml" "$ORIG_CARGO"
restore() {
  cp -f "$ORIG_CARGO" "${COMMONS_DIR}/Cargo.toml"
  unlink "$ORIG_CARGO"
  if [ -n "$SAVED_BIN" ]; then
    cp -f "$SAVED_BIN" "$HOST_BIN"
    unlink "$SAVED_BIN"
  fi
}
trap restore EXIT

python3 - "$COMMONS_DIR/Cargo.toml" "$RPM_VERSION" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
ver = sys.argv[2]
text = path.read_text(encoding="utf-8")
out = []
in_package = False
replaced = False
for line in text.splitlines(keepends=True):
    if line.startswith("[package]"):
        in_package = True
        out.append(line)
        continue
    if in_package and line.startswith("["):
        in_package = False
    if in_package and line.startswith("version = ") and not replaced:
        nl = "\n" if line.endswith("\n") else ""
        out.append(f'version = "{ver}"{nl}')
        replaced = True
        continue
    out.append(line)
if not replaced:
    raise SystemExit("Cargo.toml [package] version not found")
path.write_text("".join(out), encoding="utf-8")
PY

cd "${COMMONS_DIR}"
cargo generate-rpm --arch "$RPM_ARCH" -o "${COMMONS_DIR}/artifacts/blvm-${VERSION}-1.${RPM_ARCH}.rpm"

OUT="${COMMONS_DIR}/artifacts/blvm-${VERSION}-1.${RPM_ARCH}.rpm"
if [ ! -f "$OUT" ]; then
  echo "ERROR: cargo-generate-rpm did not produce ${OUT}" >&2
  exit 1
fi
echo "[SUCCESS] ${OUT}"
