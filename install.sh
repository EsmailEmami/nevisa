#!/bin/sh
# Nevisa desktop for Debian/Ubuntu amd64. Run with sh, without sudo.
set -eu

version=0.7.0
sha256=29e8dc5b7a8a63b93a0b9487d590207f4f1baf3c53bd76a4383dc2201038531d
file=Nevisa-Linux-amd64.deb
url="https://github.com/EsmailEmami/nevisa/releases/download/v$version/$file"

fail() { printf '%s\n' "$*" >&2; exit 1; }
usage() { printf '%s\n' "Usage: sh install.sh [--check | --help]" "  --check  Download and verify without installing."; }
[ "$#" -le 1 ] || { usage >&2; exit 2; }
case "${1:-}" in
    --help|-h) usage; exit 0 ;;
    --check|'') ;;
    *) usage >&2; exit 2 ;;
esac

[ "$(uname -s)" = Linux ] || fail "This installer requires Linux."
for tool in dpkg dpkg-deb apt-get sha256sum mktemp; do
    command -v "$tool" >/dev/null || fail "Missing $tool. Use Debian or Ubuntu amd64."
done
[ "$(dpkg --print-architecture)" = amd64 ] || fail "Only Debian/Ubuntu amd64 is supported."
tmp=$(mktemp -d /tmp/nevisa.XXXXXXXX)
trap 'rm -rf -- "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
deb="$tmp/$file"
printf 'Downloading Nevisa %s for Linux amd64...\n' "$version"
if command -v curl >/dev/null; then
    curl -fsSL --proto '=https' --proto-redir '=https' --retry 3 --connect-timeout 20 -o "$deb" "$url"
elif command -v wget >/dev/null; then
    wget --https-only --tries=3 -O "$deb" "$url"
else
    fail "Install curl or wget first."
fi
printf '%s  %s\n' "$sha256" "$deb" | sha256sum -c - || fail "Invalid checksum. Installation stopped."
[ "$(dpkg-deb -f "$deb" Package)" = nevisa-desktop ] &&
[ "$(dpkg-deb -f "$deb" Architecture)" = amd64 ] &&
[ "$(dpkg-deb -f "$deb" Version)" = "$version" ] || fail "Unexpected package metadata."
printf 'Verified Nevisa %s (amd64).\n' "$version"
[ "${1:-}" != --check ] || exit 0

# Permit the _apt sandbox to traverse this temporary directory.
chmod 711 "$tmp"
chmod 644 "$deb"
if [ "$(id -u)" = 0 ]; then
    apt-get install -y --no-remove "$deb"
else
    command -v sudo >/dev/null || fail "sudo is required to install system packages."
    sudo apt-get install -y --no-remove "$deb"
fi
printf '%s\n' "Installed. Open Nevisa from the applications menu or run /usr/bin/nevisa-desktop."
if [ "${XDG_SESSION_TYPE:-}" = wayland ]; then
    printf '%s\n' "Global push-to-talk requires X11. Record and Import are available inside Nevisa."
fi
