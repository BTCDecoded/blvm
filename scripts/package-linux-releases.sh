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

echo "--- Rebuild base (Linux) ---
"
"${ROOT}/blvm/scripts/rebuild-for-release.sh" base "${ROOT}"

"${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 base
"${ROOT}/blvm/scripts/package-arch.sh" "${VERSION}"
"${ROOT}/blvm/scripts/package-rpm-from-deb.sh" "${VERSION}" base

# The install page matches these names. Experimental rebuild below replaces target/release.
ART="${ROOT}/blvm/artifacts"
mkdir -p "$ART"
cp -f "${ROOT}/blvm/target/release/blvm" "${ART}/blvm-${VERSION}-linux-x86_64"
chmod +x "${ART}/blvm-${VERSION}-linux-x86_64"
if [ -f "${ROOT}/blvm/target/x86_64-pc-windows-gnu/release/blvm.exe" ]; then
  cp -f "${ROOT}/blvm/target/x86_64-pc-windows-gnu/release/blvm.exe" \
    "${ART}/blvm-${VERSION}-windows-x86_64.exe"
fi
if [ -f "${ROOT}/blvm/target/aarch64-unknown-linux-gnu/release/blvm" ]; then
  cp -f "${ROOT}/blvm/target/aarch64-unknown-linux-gnu/release/blvm" \
    "${ART}/blvm-${VERSION}-linux-aarch64"
  chmod +x "${ART}/blvm-${VERSION}-linux-aarch64"
fi
if ! compgen -G "${ART}/*.rpm" >/dev/null; then
  echo "--- RPM via cargo-generate-rpm (alien did not produce one) ---"
  if ! command -v cargo-generate-rpm >/dev/null 2>&1; then
    cargo install cargo-generate-rpm --locked
  fi
  (cd "${ROOT}/blvm" && cargo generate-rpm)
  rpm_src="$(find "${ROOT}/blvm/target" -name '*.rpm' | head -1)"
  if [ -n "${rpm_src}" ]; then
    cp -f "${rpm_src}" "${ART}/blvm-${VERSION}-1.x86_64.rpm"
  fi
fi

echo "--- Rebuild experimental (Linux) ---
"
"${ROOT}/blvm/scripts/rebuild-for-release.sh" experimental "${ROOT}"

"${ROOT}/blvm/scripts/package-deb.sh" "${VERSION}" amd64 experimental
"${ROOT}/blvm/scripts/package-rpm-from-deb.sh" "${VERSION}" experimental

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
  "${ART}/blvm-${VERSION}-x86_64.pkg.tar.gz"
do
  if [ ! -f "$req" ]; then
    echo "ERROR: missing install artifact: $req" >&2
    missing=1
  fi
done
if ! compgen -G "${ART}/*x86_64*.rpm" >/dev/null; then
  echo "ERROR: missing install artifact: ${ART}/*x86_64*.rpm" >&2
  missing=1
fi
if [ "$missing" -ne 0 ]; then
  exit 1
fi

echo "✅ Linux packaging complete"
