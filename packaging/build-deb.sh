#!/usr/bin/env bash
# Build hk-login-screen_<version>_all.deb with dpkg-deb (no debhelper needed).
# Usage: packaging/build-deb.sh [version]   (default: read VERSION from app)
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"

VERSION="${1:-$(sed -n 's/^VERSION = "\([^"]*\)".*/\1/p' hk-login-screen | head -n1)}"
[ -n "$VERSION" ] || { echo "could not determine version" >&2; exit 1; }

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
PKG="$STAGE/hk-login-screen_${VERSION}_all"
mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin" "$PKG/usr/share/applications" \
         "$PKG/usr/share/hk-login-screen" \
         "$PKG/usr/share/icons/hicolor/scalable/apps" \
         "$PKG/usr/share/doc/hk-login-screen"

# PNG assets may ship base64-encoded in the GitHub repo (*.png.b64);
# accept either form so local and CI builds produce identical packages.
asset() {  # asset <repo-relative-path-without-.b64> <dest>
  if [ -f "$ROOT/$1" ]; then
    install -m 644 "$ROOT/$1" "$2"
  elif [ -f "$ROOT/$1.b64" ]; then
    base64 -d "$ROOT/$1.b64" > "$2" && chmod 644 "$2"
  else
    echo "missing asset: $1" >&2; exit 1
  fi
}

install -m 755 hk-login-screen        "$PKG/usr/bin/hk-login-screen"
install -m 755 hk-login-screen-helper "$PKG/usr/bin/hk-login-screen-helper"
install -m 644 hk-login-screen.desktop \
  "$PKG/usr/share/applications/hk-login-screen.desktop"
asset assets/logo.png       "$PKG/usr/share/hk-login-screen/logo.png"
asset assets/logo-small.png "$PKG/usr/share/hk-login-screen/logo-small.png"
install -m 644 assets/github.svg "$PKG/usr/share/hk-login-screen/github.svg"
asset assets/icons/hk-login-screen-256.png \
  "$PKG/usr/share/hk-login-screen/icon.png"
install -m 644 assets/icons/hk-login-screen.svg \
  "$PKG/usr/share/icons/hicolor/scalable/apps/hk-login-screen.svg"
for sz in 48 64 128 256 512; do
  install -d "$PKG/usr/share/icons/hicolor/${sz}x${sz}/apps"
  asset "assets/icons/hk-login-screen-${sz}.png" \
    "$PKG/usr/share/icons/hicolor/${sz}x${sz}/apps/hk-login-screen.png"
done
install -m 644 README.md "$PKG/usr/share/doc/hk-login-screen/README.md"
install -m 644 LICENSE   "$PKG/usr/share/doc/hk-login-screen/copyright"

sed "s/^Version:.*/Version: $VERSION/" packaging/debian/control \
  > "$PKG/DEBIAN/control"
for s in postinst prerm postrm; do
  install -m 755 "packaging/debian/$s" "$PKG/DEBIAN/$s"
done
(cd "$PKG" && find usr -type f -exec md5sum {} + > DEBIAN/md5sums)

mkdir -p "$ROOT/dist"
OUT="$ROOT/dist/hk-login-screen_${VERSION}_all.deb"
dpkg-deb --build --root-owner-group "$PKG" "$OUT"
echo "Built: $OUT"
dpkg-deb --info "$OUT" | sed -n '1,20p'
