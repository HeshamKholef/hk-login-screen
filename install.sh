#!/usr/bin/env bash
# HK Login Screen installer — idempotent. Run: sudo ./install.sh
set -euo pipefail
cd "$(dirname "$0")"
[ "$(id -u)" -eq 0 ] || { echo "Run with sudo: sudo ./install.sh"; exit 1; }
TARGET_USER="${SUDO_USER:-$(logname 2>/dev/null || echo "$USER")}"
echo "Installing for user: $TARGET_USER"

# PNG assets ship base64-encoded (.png.b64) so the repo stays text-only;
# decode on install. Works with plain .png too if present.
install_png() { # install_png <src.png> <dest>
  if [ -f "$1" ]; then install -m 644 "$1" "$2";
  else base64 -d "$1.b64" > "$2.tmp" && install -m 644 "$2.tmp" "$2" && rm -f "$2.tmp"; fi
}

install -m 755 hk-login-screen        /usr/local/bin/hk-login-screen
install -m 755 hk-login-screen-helper /usr/local/bin/hk-login-screen-helper
install -m 644 hk-login-screen.desktop /usr/share/applications/hk-login-screen.desktop
install -d /usr/share/hk-login-screen
install_png assets/logo.png /usr/share/hk-login-screen/logo.png
install_png assets/logo-small.png /usr/share/hk-login-screen/logo-small.png
install -m 644 assets/github.svg /usr/share/hk-login-screen/github.svg
install_png assets/icons/hk-login-screen-256.png /usr/share/hk-login-screen/icon.png
install -d /usr/share/icons/hicolor/scalable/apps
install -m 644 assets/icons/hk-login-screen.svg /usr/share/icons/hicolor/scalable/apps/hk-login-screen.svg
for sz in 48 64 128 256; do
  install -d /usr/share/icons/hicolor/${sz}x${sz}/apps
  install_png assets/icons/hk-login-screen-${sz}.png /usr/share/icons/hicolor/${sz}x${sz}/apps/hk-login-screen.png
done
gtk-update-icon-cache -q /usr/share/icons/hicolor 2>/dev/null || true

# Remember the pre-app login background so "Restore previous" works.
install -d /etc/hk-login-screen
GREETER=/etc/gdm3/greeter.dconf-defaults
if [ ! -f /etc/hk-login-screen/original-uri ]; then
  URI=$(grep -oP "^background-picture-uri='\K[^']+" "$GREETER" 2>/dev/null || true)
  [ -n "${URI:-}" ] && echo "$URI" > /etc/hk-login-screen/original-uri || true
fi
[ -f "$GREETER.hk-backup" ] || cp -a "$GREETER" "$GREETER.hk-backup"

# Narrow passwordless sudo: exact helper commands only, nothing else.
cat > /etc/sudoers.d/hk-login-screen <<EOF
$TARGET_USER ALL=(root) NOPASSWD: /usr/local/bin/hk-login-screen-helper apply, /usr/local/bin/hk-login-screen-helper restore-merlin, /usr/local/bin/hk-login-screen-helper restore-ubuntu
EOF
chmod 440 /etc/sudoers.d/hk-login-screen
visudo -cf /etc/sudoers.d/hk-login-screen
echo "✅ HK Login Screen installed. Open it from the app grid."
