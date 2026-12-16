#!/usr/bin/env bash
# HK Login Screen uninstaller — restores previous login background first.
set -euo pipefail
[ "$(id -u)" -eq 0 ] || { echo "Run with sudo: sudo ./uninstall.sh"; exit 1; }
/usr/local/bin/hk-login-screen-helper restore-merlin 2>/dev/null || true
rm -f /usr/local/bin/hk-login-screen /usr/local/bin/hk-login-screen-helper
rm -f /usr/share/applications/hk-login-screen.desktop
rm -rf /usr/share/hk-login-screen
rm -f /usr/share/icons/hicolor/scalable/apps/hk-login-screen.svg
for sz in 48 64 128 256; do rm -f /usr/share/icons/hicolor/x/apps/hk-login-screen.png; done
rm -f /etc/sudoers.d/hk-login-screen
rm -f /usr/share/backgrounds/hk-login-screen.jpg
gtk-update-icon-cache -q /usr/share/icons/hicolor 2>/dev/null || true
echo "✅ Uninstalled. Previous login background restored."
echo "   (Kept: /etc/hk-login-screen/original-uri and greeter backup.)"
