#!/bin/bash
# Build .rpm from an existing .deb using alien (works on Debian/Ubuntu hosts).
# Usage: package-rpm-from-deb.sh <semver> <base|experimental> [amd64|arm64]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMONS_DIR="$(dirname "$SCRIPT_DIR")"
VERSION="${1:?}"
VARIANT="${2:-base}"
DEB_ARCH="${3:-amd64}"

if [ "$DEB_ARCH" != "amd64" ] && [ "$DEB_ARCH" != "arm64" ]; then
  echo "ERROR: deb arch must be amd64 or arm64" >&2
  exit 1
fi

if [ "$VARIANT" = "base" ]; then
  PACKAGE_NAME="blvm"
elif [ "$VARIANT" = "experimental" ]; then
  PACKAGE_NAME="blvm-experimental"
else
  echo "ERROR: variant must be base or experimental" >&2
  exit 1
fi

DEB_NAME="${PACKAGE_NAME}_${VERSION}_${DEB_ARCH}.deb"
if [ "$DEB_ARCH" = "amd64" ]; then
  RPM_ARCH="x86_64"
else
  RPM_ARCH="aarch64"
fi
RPM_NAME="${PACKAGE_NAME}-${VERSION}-1.${RPM_ARCH}.rpm"

DEB="${COMMONS_DIR}/artifacts/${DEB_NAME}"
if [ ! -f "$DEB" ]; then
  echo "[WARN] No $DEB — skip RPM (build .deb first)" >&2
  exit 0
fi

if ! command -v alien >/dev/null; then
  echo "[INFO] alien not installed; skipping RPM (apt install alien to enable)"
  exit 0
fi

log_info() { echo "[INFO] $1"; }

log_info "Converting ${DEB_NAME} to RPM with alien..."
cd "${COMMONS_DIR}/artifacts"
# alien writes RPM in cwd; may need fakeroot
before="$(mktemp)"
find . -maxdepth 1 -name '*.rpm' -printf '%f\n' | LC_ALL=C sort > "$before"
if command -v fakeroot >/dev/null; then
  fakeroot alien --to-rpm --scripts "$DEB" || {
    echo "[WARN] alien failed (non-fatal)"
    unlink "$before"
    exit 0
  }
else
  sudo alien --to-rpm --scripts "$DEB" || {
    echo "[WARN] alien failed (non-fatal)"
    unlink "$before"
    exit 0
  }
fi

produced=""
while IFS= read -r rpm; do
  if ! grep -Fxq "$rpm" "$before"; then
    produced="$rpm"
    break
  fi
done < <(find . -maxdepth 1 -name '*.rpm' -printf '%f\n' | LC_ALL=C sort)
unlink "$before"

if [ -z "$produced" ]; then
  echo "[WARN] alien did not produce a new RPM for ${DEB_NAME}" >&2
  exit 0
fi
if [ "$produced" != "$RPM_NAME" ]; then
  mv -f "$produced" "$RPM_NAME"
fi

echo "[SUCCESS] ${RPM_NAME}"
