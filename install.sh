#!/usr/bin/env sh
# wherex installer: downloads the right pre-built binary for this machine.
#
#   curl -fsSL https://raw.githubusercontent.com/cumulus13/wherex/main/install.sh | sh
#
# Environment:
#   WHEREX_VERSION   tag to install, e.g. v0.1.0 (default: latest release)
#   WHEREX_BIN_DIR   install directory (default: $PREFIX/bin on Termux, /usr/local/bin if
#                    writable, otherwise ~/.local/bin)
set -eu

REPO="cumulus13/wherex"

say() { printf '%s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || die "curl is required"
command -v tar >/dev/null 2>&1 || die "tar is required"

os=$(uname -s)
arch=$(uname -m)

termux=0
case "${PREFIX:-}" in *com.termux*) termux=1 ;; esac

target=""
case "$os" in
  Linux)
    if [ "$termux" = 1 ] || [ -n "${ANDROID_ROOT:-}" ]; then
      case "$arch" in
        aarch64|arm64) target="aarch64-linux-android" ;;
        armv7l|armv8l|arm) target="armv7-linux-androideabi" ;;
        x86_64) target="x86_64-linux-android" ;;
        i686|i386) target="i686-linux-android" ;;
      esac
    else
      case "$arch" in
        x86_64|amd64) target="x86_64-unknown-linux-musl" ;;
        aarch64|arm64) target="aarch64-unknown-linux-musl" ;;
        armv7l|armv8l) target="armv7-unknown-linux-musleabihf" ;;
        armv6l) target="arm-unknown-linux-gnueabihf" ;;
        i686|i386) target="i686-unknown-linux-gnu" ;;
        riscv64) target="riscv64gc-unknown-linux-gnu" ;;
        ppc64le) target="powerpc64le-unknown-linux-gnu" ;;
        s390x) target="s390x-unknown-linux-gnu" ;;
      esac
    fi
    ;;
  Darwin)
    case "$arch" in
      arm64) target="aarch64-apple-darwin" ;;
      x86_64) target="x86_64-apple-darwin" ;;
    esac
    ;;
  FreeBSD)
    [ "$arch" = "amd64" ] && target="x86_64-unknown-freebsd"
    ;;
esac
[ -n "$target" ] || die "unsupported platform: $os $arch (try: cargo install wherex)"

tag="${WHEREX_VERSION:-}"
if [ -z "$tag" ]; then
  url=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") \
    || die "cannot determine the latest release"
  tag="${url##*/}"
fi

name="wherex-${tag}-${target}"
archive="${name}.tar.gz"
base="https://github.com/$REPO/releases/download/${tag}"

tmp=$(mktemp -d 2>/dev/null || mktemp -d -t wherex)
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading ${archive} ..."
curl -fsSL "${base}/${archive}" -o "${tmp}/${archive}" || die "download failed: ${base}/${archive}"

if curl -fsSL "${base}/${archive}.sha256" -o "${tmp}/${archive}.sha256" 2>/dev/null; then
  expected=$(cut -d' ' -f1 < "${tmp}/${archive}.sha256")
  if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "${tmp}/${archive}" | cut -d' ' -f1)
  elif command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "${tmp}/${archive}" | cut -d' ' -f1)
  else
    actual="$expected"
    say "warning: no sha256 tool found, skipping verification"
  fi
  [ "$expected" = "$actual" ] || die "checksum mismatch"
fi

tar xzf "${tmp}/${archive}" -C "$tmp"

if [ -n "${WHEREX_BIN_DIR:-}" ]; then
  dest="$WHEREX_BIN_DIR"
elif [ "$termux" = 1 ]; then
  dest="${PREFIX}/bin"
elif [ -w /usr/local/bin ]; then
  dest="/usr/local/bin"
else
  dest="${HOME}/.local/bin"
fi
mkdir -p "$dest"

for b in wherex wx; do
  cp "${tmp}/${name}/${b}" "${dest}/${b}"
  chmod 755 "${dest}/${b}"
done

say "Installed wherex and wx ${tag} (${target}) to ${dest}"
case ":${PATH}:" in
  *":${dest}:"*) ;;
  *) say "note: ${dest} is not in your PATH" ;;
esac
