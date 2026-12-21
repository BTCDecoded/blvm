#!/bin/bash
# Build Linux distribution packages on the self-hosted worker (.deb, Arch-style .pkg.tar.gz, optional .rpm via alien).
# Expects sibling repos already checked out under workspace root (same as release workflow).
# Usage: package-linux-releases.sh <semver-without-v-prefix> <workspace-root>
set -euo pipefail

VERSION="${1:?}"
ROOT="${2:?}"

export RUSTFLAGS="${RUSTFLAGS:--C debuginfo=0}"
export RELEASE_PLATFORM=linux

echo "=== Linux packages for blvm ${VERSION} ==="

chmod +x "${ROOT}/blvm/scripts/rebuild-for-release.sh" 2>/dev/null || true

ART="${ROOT}/blvm/artifacts"
mkdir -p "$ART"

if [ "${SKIP_REBUILD:-0}" = "1" ]; then
  echo "--- Using pre-built base & experimental binaries (SKIP_REBUILD=1) ---"
  BASE_X86_BIN="${ART}/blvm-${VERSION}-linux-x86_64"
  AARCH64_BIN="${ART}/blvm-${VERSION}-linux-aarch64"
  EXP_X86_BIN="${ROOT}/blvm/target/release/blvm"
  for req_bin in "$BASE_X86_BIN" "$AARCH64_BIN" "$EXP_X86_BIN"; do
    if [ ! -f "$req_bin" ]; then
      echo "ERROR: pre-built binary missing: $req_bin" >&2
      exit 1
    fi
  done
  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 base "$BASE_X86_BIN"
  "${ROOT}/blvm/scripts/package-arch.sh" "${VERSION}" x86_64 "$BASE_X86_BIN"
  "${ROOT}/blvm/scripts/package-rpm.sh" "${VERSION}" x86_64 "$BASE_X86_BIN"
  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" arm64 base "$AARCH64_BIN"
  "${ROOT}/blvm/scripts/package-arch.sh" "${VERSION}" aarch64 "$AARCH64_BIN"
  "${ROOT}/blvm/scripts/package-rpm.sh" "${VERSION}" aarch64 "$AARCH64_BIN"
  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 experimental "$EXP_X86_BIN"
  "${ROOT}/blvm/scripts/package-rpm-from-deb.sh" "${VERSION}" experimental
else
  echo "--- Rebuild base (Linux) ---
"
  "${ROOT}/blvm/scripts/rebuild-for-release.sh" base "${ROOT}"

  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 base
  "${ROOT}/blvm/scripts/package-arch.sh" "${VERSION}"
  "${ROOT}/blvm/scripts/package-rpm.sh" "${VERSION}" x86_64

  # The install page matches these names. Experimental rebuild below replaces target/release.
  cp -f "${ROOT}/blvm/target/release/blvm" "${ART}/blvm-${VERSION}-linux-x86_64"
  chmod +x "${ART}/blvm-${VERSION}-linux-x86_64"
  if [ -f "${ROOT}/blvm/target/x86_64-pc-windows-gnu/release/blvm.exe" ]; then
    cp -f "${ROOT}/blvm/target/x86_64-pc-windows-gnu/release/blvm.exe" \
      "${ART}/blvm-${VERSION}-windows-x86_64.exe"
  fi
  AARCH64_BIN="${ROOT}/blvm/target/aarch64-unknown-linux-gnu/release/blvm"
  if [ ! -f "$AARCH64_BIN" ] && [ -f "${ROOT}/blvm/blvm-${VERSION}-linux-aarch64" ]; then
    mkdir -p "${ROOT}/blvm/target/aarch64-unknown-linux-gnu/release"
    cp -f "${ROOT}/blvm/blvm-${VERSION}-linux-aarch64" "$AARCH64_BIN"
    chmod +x "$AARCH64_BIN"
  fi
  if [ ! -f "$AARCH64_BIN" ]; then
    echo "ERROR: aarch64 binary missing: $AARCH64_BIN" >&2
    exit 1
  fi
  cp -f "$AARCH64_BIN" "${ART}/blvm-${VERSION}-linux-aarch64"
  chmod +x "${ART}/blvm-${VERSION}-linux-aarch64"
  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" arm64 base "$AARCH64_BIN"
  "${ROOT}/blvm/scripts/package-arch.sh" "${VERSION}" aarch64 "$AARCH64_BIN"
  "${ROOT}/blvm/scripts/package-rpm.sh" "${VERSION}" aarch64 "$AARCH64_BIN"

  echo "--- Rebuild experimental (Linux) ---
"
  "${ROOT}/blvm/scripts/rebuild-for-release.sh" experimental "${ROOT}"

  "${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 experimental
  "${ROOT}/blvm/scripts/package-rpm-from-deb.sh" "${VERSION}" experimental
fi

ART="${ROOT}/blvm/artifacts"
if [ -d "$ART" ]; then
  (
    cd "$ART"
    : > SHA256SUMS-linux-packages.txt
    shopt -s nullglob
    for f in ./*.deb ./*.rpm ./*.pkg.tar.gz; do
      sha256sum "$f" >> SHA256SUMS-linux-packages.txt || true
    done
  )
  echo "✅ Checksums: ${ART}/SHA256SUMS-linux-packages.txt"
fi

missing=0
for req in \
  "${ART}/blvm-${VERSION}-linux-x86_64" \
  "${ART}/blvm-${VERSION}-linux-aarch64" \
  "${ART}/blvm-${VERSION}-windows-x86_64.exe" \
  "${ART}/blvm_${VERSION}_amd64.deb" \
  "${ART}/blvm_${VERSION}_arm64.deb" \
  "${ART}/blvm-${VERSION}-x86_64.pkg.tar.gz" \
  "${ART}/blvm-${VERSION}-aarch64.pkg.tar.gz" \
  "${ART}/blvm-${VERSION}-1.x86_64.rpm" \
  "${ART}/blvm-${VERSION}-1.aarch64.rpm"
do
  if [ ! -f "$req" ]; then
    echo "ERROR: missing install artifact: $req" >&2
    missing=1
  fi
done
for pkg in \
  "${ART}/blvm-${VERSION}-x86_64.pkg.tar.gz" \
  "${ART}/blvm-${VERSION}-aarch64.pkg.tar.gz"
do
  if [ -f "$pkg" ] && ! tar -tzf "$pkg" .PKGINFO >/dev/null 2>&1; then
    echo "ERROR: ${pkg} is missing .PKGINFO" >&2
    missing=1
  fi
  if [ -f "$pkg" ] && command -v pacman >/dev/null 2>&1; then
    pacman -Qp "$pkg" >/dev/null
  fi
done
if [ "$missing" -ne 0 ]; then
  exit 1
fi

echo "✅ Linux packaging complete"
