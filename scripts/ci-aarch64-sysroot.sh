#!/usr/bin/env bash
# Debian 11 (glibc 2.31) aarch64 sysroot for the release cross build.
#
# The host cross gcc (Arch's aarch64-linux-gnu-gcc) ships glibc 2.38+ headers.
# Linking with it records GLIBC_2.38 (__isoc23_strtol) and GLIBC_2.39
# (pidfd_spawnp). Raspberry Pi OS Bookworm is glibc 2.36 and refuses that
# binary. This sysroot is the floor: glibc 2.31, which Bookworm and Ubuntu
# 22.04 both load.
#
# Source this file, then call blvm_prepare_aarch64_sysroot. It exports
# BLVM_AARCH64_SYSROOT, BLVM_AARCH64_CC, and BLVM_AARCH64_CXX.
set -euo pipefail

blvm_prepare_aarch64_sysroot() {
  local cache="${BLVM_AARCH64_SYSROOT_CACHE:-${HOME}/.cache/blvm-aarch64-glibc231}"
  local root="${cache}/sysroot"
  local stamp="${cache}/prepared"
  local base="http://deb.debian.org/debian"
  local -a debs=(
    "pool/main/g/glibc/libc6_2.31-13+deb11u11_arm64.deb baaa9aa184e2f21738c5819055e6740cc5b22f198e3f416e33f82b40ff6933d8"
    "pool/main/g/glibc/libc6-dev_2.31-13+deb11u11_arm64.deb 28d478134722dcd4b0bd2045a199301d18713bf95947b9fce66634e7aeacab2e"
    "pool/main/l/linux/linux-libc-dev_5.10.223-1_arm64.deb 8b6374a64412d33eac61d74f77b8f932da4b8a707ea8a614791e2a35b8917618"
    "pool/main/g/gcc-10/libgcc-s1_10.2.1-6_arm64.deb e2fcdb378d3c1ad1bcb64d4fb6b37aab44011152beca12a4944f435a2582df1f"
    "pool/main/libx/libxcrypt/libcrypt1_4.4.18-4_arm64.deb 22b586b29e840dabebf0bf227d233376628b87954915d064bc142ae85d1b7979"
  )

  if ! command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
    echo "ERROR: aarch64-linux-gnu-gcc not found" >&2
    return 1
  fi
  if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required to unpack the aarch64 sysroot" >&2
    return 1
  fi

  if [[ ! -f "$stamp" ]]; then
    mkdir -p "${cache}/debs" "$root"
    local item path sum dest
    for item in "${debs[@]}"; do
      path="${item%% *}"
      sum="${item##* }"
      dest="${cache}/debs/$(basename "$path")"
      if [[ ! -f "$dest" ]] || ! echo "${sum}  ${dest}" | sha256sum -c --status; then
        curl -fsSL --retry 3 -o "$dest" "${base}/${path}"
        echo "${sum}  ${dest}" | sha256sum -c --status
      fi
      if command -v dpkg-deb >/dev/null 2>&1; then
        dpkg-deb -x "$dest" "$root"
      else
        python3 - "$dest" "$root" <<'PY'
import sys, tarfile, subprocess, io
deb, root = sys.argv[1], sys.argv[2]
listing = subprocess.check_output(["ar", "t", deb], text=True).split()
member = next(n for n in listing if n.startswith("data.tar"))
raw = subprocess.check_output(["ar", "p", deb, member])
tarfile.open(fileobj=io.BytesIO(raw), mode="r:*").extractall(root)
PY
      fi
    done
    python3 - "$root" <<'PY'
import pathlib, sys
root = pathlib.Path(sys.argv[1])
lib = root / "usr/lib/aarch64-linux-gnu"
for path in lib.iterdir():
    if path.is_symlink() and path.readlink().is_absolute():
        rel = pathlib.Path("../../..") / path.readlink().relative_to("/")
        path.unlink()
        path.symlink_to(rel)
script = lib / "libc.so"
text = script.read_text()
text = text.replace("GROUP ( /", "GROUP ( =/")
text = text.replace(" AS_NEEDED ( /", " AS_NEEDED ( =/")
text = text.replace(" /usr/", " =/usr/")
script.write_text(text)
for directory in (root / "lib/aarch64-linux-gnu", lib):
    src = directory / "libgcc_s.so.1"
    link = directory / "libgcc_s.so"
    if src.exists() and not link.exists():
        link.symlink_to("libgcc_s.so.1")
PY
    printf 'glibc 2.31\n' > "$stamp"
  fi

  cat > "${cache}/gcc" <<EOF
#!/usr/bin/env bash
set -euo pipefail
sysroot="${root}"
gcc_inc=\$(aarch64-linux-gnu-gcc -print-file-name=include)
args=(
  --sysroot="\${sysroot}"
  -B"\${sysroot}/usr/lib/aarch64-linux-gnu/"
  -L"\${sysroot}/usr/lib/aarch64-linux-gnu"
  -L"\${sysroot}/lib/aarch64-linux-gnu"
)
compile=0
for a in "\$@"; do
  case "\$a" in
    -c|*.c|*.s|*.S) compile=1 ;;
  esac
done
if [[ "\$compile" -eq 1 ]]; then
  args+=(
    -nostdinc
    -isystem "\${sysroot}/usr/include"
    -isystem "\${sysroot}/usr/include/aarch64-linux-gnu"
    -isystem "\${gcc_inc}"
  )
fi
exec aarch64-linux-gnu-gcc "\${args[@]}" "\$@"
EOF
  cat > "${cache}/g++" <<EOF
#!/usr/bin/env bash
set -euo pipefail
sysroot="${root}"
exec aarch64-linux-gnu-g++ \\
  --sysroot="\${sysroot}" \\
  -B"\${sysroot}/usr/lib/aarch64-linux-gnu/" \\
  -L"\${sysroot}/usr/lib/aarch64-linux-gnu" \\
  -L"\${sysroot}/lib/aarch64-linux-gnu" \\
  "\$@"
EOF
  chmod +x "${cache}/gcc" "${cache}/g++"

  BLVM_AARCH64_SYSROOT="$root"
  BLVM_AARCH64_CC="${cache}/gcc"
  BLVM_AARCH64_CXX="${cache}/g++"
  export BLVM_AARCH64_SYSROOT BLVM_AARCH64_CC BLVM_AARCH64_CXX
}

# Fail the release if the linked binary needs a glibc newer than 2.31.
blvm_aarch64_require_glibc_231() {
  local bin="$1"
  python3 - "$bin" <<'PY'
import subprocess, sys
bin = sys.argv[1]
out = subprocess.check_output(["objdump", "-T", bin], text=True, errors="replace")
bad = []
for line in out.splitlines():
    # A weak pidfd_* with no version is the old-glibc result: the loader
    # leaves it NULL. A versioned pidfd or any __isoc23_* is a hard requirement.
    if "__isoc23_" in line or ("pidfd_" in line and "GLIBC_" in line):
        bad.append(line)
        continue
    if "GLIBC_" not in line:
        continue
    ver = line.split("GLIBC_", 1)[1].split()[0].rstrip(")")
    parts = tuple(int(x) for x in ver.split("."))
    parts = parts + (0,) * (3 - len(parts))
    if parts > (2, 31, 0):
        bad.append(line)
if bad:
    print(f"ERROR: {bin} needs glibc newer than 2.31", file=sys.stderr)
    for line in bad:
        print(line, file=sys.stderr)
    sys.exit(1)
print(f"glibc floor ok (<= 2.31): {bin}")
PY
}
