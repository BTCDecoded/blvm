#!/usr/bin/env bash
# Cross-compile blvm for aarch64-unknown-linux-gnu (Raspberry Pi 4/5, 64-bit OS).
# Links glibc 2.31 so Bookworm (2.36) and Ubuntu 22.04 (2.35) can load it.
# jemalloc is built for 16 KiB pages so a Pi 5 16 KiB kernel and a Pi 4 4 KiB
# kernel both start. OpenSSL stays vendored (iroh native-tls).
#
# Usage: ci-build-aarch64.sh <CARGO_TARGET_DIR> <VERSION>
# Writes ./blvm-${VERSION}-linux-aarch64 in the current directory (blvm repo root).
set -euo pipefail

CARGO_TARGET_DIR="${1:?CARGO_TARGET_DIR required}"
VERSION="${2:?VERSION required}"

rustup target add aarch64-unknown-linux-gnu >/dev/null 2>&1 || true

unset CC CXX CPP AR || true
# Cross builds already skip nvcc (host != target). Keep the flag so a host
# toolchain cannot relink libcudart into the published ELF.
export BLVM_SECP256K1_NO_GPU=1
RUST_SYSROOT="$(rustc --print sysroot)"
export RUSTFLAGS="--remap-path-prefix=${HOME}=/build --remap-path-prefix=${RUST_SYSROOT}=/rustlib --remap-path-prefix=${GITHUB_WORKSPACE:-/src}=/src"
export CARGO_TARGET_DIR

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=ci-aarch64-sysroot.sh
source "${SCRIPT_DIR}/ci-aarch64-sysroot.sh"
blvm_prepare_aarch64_sysroot
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${BLVM_AARCH64_CC}"
export CC_aarch64_unknown_linux_gnu="${BLVM_AARCH64_CC}"
export CXX_aarch64_unknown_linux_gnu="${BLVM_AARCH64_CXX}"
export AR_aarch64_unknown_linux_gnu=aarch64-linux-gnu-ar
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR="${BLVM_AARCH64_SYSROOT}"
# 16 KiB. jemalloc aborts when the kernel page is larger than this, and a
# 16 KiB build still starts on a 4 KiB kernel.
export JEMALLOC_SYS_WITH_LG_PAGE=14

# shellcheck source=ci-portable-cross-features.sh
source "${SCRIPT_DIR}/ci-portable-cross-features.sh"
# The shared Linux feature list leaves jemalloc off. The aarch64 asset needs
# it, at the page size above, so Pi 5's 16 KiB kernel can start.
AARCH64_FEATURES="${BLVM_LINUX_RELEASE_FEATURES},blvm-node/jemalloc"

echo "=== aarch64 cross-compile (glibc 2.31, jemalloc 16 KiB pages) ==="
cargo build --release --locked \
  --target aarch64-unknown-linux-gnu \
  --no-default-features \
  --features "${AARCH64_FEATURES}"

BIN="${CARGO_TARGET_DIR}/aarch64-unknown-linux-gnu/release/blvm"
if [[ ! -f "$BIN" ]]; then
  echo "ERROR: aarch64 binary missing: $BIN" >&2
  exit 1
fi

OUT="./blvm-${VERSION}-linux-aarch64"
cp -f "$BIN" "$OUT"
chmod +x "$OUT"
if readelf -d "$OUT" | grep -q 'libcudart'; then
  echo "ERROR: ${OUT} needs libcudart" >&2
  exit 1
fi
if strings "$OUT" | grep -q '/var/lib/github-runner'; then
  echo "ERROR: ${OUT} still names the runner home" >&2
  exit 1
fi
blvm_aarch64_require_glibc_231 "$OUT"
echo "✅ aarch64 binary: $(file "$OUT")"
echo "✅ $(ls -lh "$OUT")"
