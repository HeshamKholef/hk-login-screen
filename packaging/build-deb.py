import gzip, os, pathlib, shutil, subprocess

SRC = pathlib.Path.home()/"workspace/hk-login-screen"
ROOT = pathlib.Path("/tmp/hk-login-deb/root")
OUT = pathlib.Path.home()/"workspace/release-hk-login-screen-v1.2.0/hk-login-screen_1.2.0_all.deb"
FOOTER = "Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net"
if ROOT.exists(): shutil.rmtree(ROOT.parent)
def put(rel, content, mode=0o644):
    p = ROOT/rel; p.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(content, bytes): p.write_bytes(content)
    else: p.write_text(content)
    p.chmod(mode); return p

# --- app (deb layout: /usr/bin instead of install.sh's /usr/local/bin) ---
app = (SRC/"hk-login-screen").read_text()
assert 'HELPER = "/usr/local/bin/hk-login-screen-helper"' in app
app = app.replace('HELPER = "/usr/local/bin/hk-login-screen-helper"',
                  'HELPER = "/usr/bin/hk-login-screen-helper"')
put("usr/bin/hk-login-screen", app, 0o755)
put("usr/bin/hk-login-screen-helper", (SRC/"hk-login-screen-helper").read_text(), 0o755)

desktop = (SRC/"hk-login-screen.desktop").read_text()
desktop = desktop.replace("Exec=/usr/local/bin/hk-login-screen", "Exec=/usr/bin/hk-login-screen")
if "StartupWMClass" not in desktop:
    desktop = desktop.rstrip("\n") + "\nStartupWMClass=net.hkmedia.HkLoginScreen\n"
put("usr/share/applications/hk-login-screen.desktop", desktop)
put("usr/share/icons/hicolor/256x256/apps/hk-login-screen.png",
    (SRC/"hk-login-screen.png").read_bytes())

# --- docs ---
readme = f"""HK Login Screen 1.2.0 — Ubuntu (GDM) login screen photo
==========================================================

A small, clean app to change your Ubuntu (GDM) login screen
background photo — pick a photo, tweak it (fill/fit/center, darken,
blur, zoom, position, live preview), one click, done. Restore your
previous background or the Ubuntu default anytime. Photo only — GDM
natively supports a background photo, not video.

Install (Debian package)
------------------------
  sudo apt install ./hk-login-screen_1.2.0_all.deb

Then open HK Login Screen from the app grid. Requires Ubuntu with
GDM, Python 3, PyGObject (GTK4 + libadwaita) and Pillow (pulled in
as package dependencies).

How the privileged helper works
-------------------------------
Changing the GDM background requires root. The package installs a
root-owned helper (/usr/bin/hk-login-screen-helper) and a
narrowly-scoped sudoers rule (/etc/sudoers.d/hk-login-screen)
allowing the installing user (or the sudo group, when the package
is installed without SUDO_USER set) to run exactly three fixed
commands, passwordless:

  hk-login-screen-helper apply | restore-merlin | restore-ubuntu

The helper takes no user-supplied paths: apply copies one fixed
staged JPEG (~/.cache/hk-login-screen/staged.jpg, validated as
JPEG) to /usr/share/backgrounds/hk-login-screen.jpg and updates
background-picture-uri in /etc/gdm3/greeter.dconf-defaults (backup
kept as greeter.dconf-defaults.hk-backup). Your pre-app background
URI is saved in /etc/hk-login-screen/original-uri for restore.
Note: if you previously installed via install.sh (/usr/local/bin),
remove that copy first so the two installs do not mix.

Uninstall
---------
  sudo apt remove hk-login-screen

Restores your previous login background first, then removes the
app, helper, desktop entry, icon, sudoers rule and the staged GDM
background. Kept: /etc/hk-login-screen/original-uri and the greeter
backup (sudo apt purge hk-login-screen removes those too).

License: MIT — Hesham Kholef / HK Media (see copyright file).

{FOOTER}
"""
put("usr/share/doc/hk-login-screen/README.md", readme)

mit = (SRC/"LICENSE").read_text().strip().splitlines()
mit_indented = "\n".join((" " + l) if l.strip() else " ." for l in mit[2:])
copyright_ = f"""Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: HK Login Screen
Source: https://www.hotshells.net

Files: *
Copyright: 2026 Hesham Kholef / HK Media
License: MIT
{mit_indented}

{FOOTER}
"""
put("usr/share/doc/hk-login-screen/copyright", copyright_)

changelog = """hk-login-screen (1.2.0) unstable; urgency=medium

  * Final 1.2.0 release, packaged as a Debian package (.deb,
    Architecture: all) for Ubuntu/GDM: app and root-owned helper in
    /usr/bin, desktop entry and icon, narrow passwordless sudoers
    rule for the three fixed helper commands created in postinst,
    previous login background restored on remove.
  * Windows companion verified by Hesham on hk-pc (lock + sign-in
    photo, clear sign-in) and released as 1.2.0 alongside.

 -- Hesham Kholef <heshamkholef@gmail.com>  Sun, 27 Dec 2026 12:51:17 +0200
"""
p = ROOT/"usr/share/doc/hk-login-screen/changelog.gz"
p.parent.mkdir(parents=True, exist_ok=True)
with gzip.GzipFile(filename="", mode="wb", fileobj=open(p,"wb"), mtime=0) as gz:
    gz.write(changelog.encode())
p.chmod(0o644)

def man(name, section_desc, body):
    return f""".TH {name.upper()} 1 "December 2026" "HK Login Screen 1.2.0" "User Commands"
.SH NAME
{name} \\- {section_desc}
.SH SYNOPSIS
.B {name}
{body}
.SH SEE ALSO
https://www.hotshells.net
.PP
{FOOTER}
"""
man1 = man("hk-login-screen", "change the Ubuntu (GDM) login screen background photo",
""".SH DESCRIPTION
.B hk-login-screen
is a small GTK4/libadwaita app to change the Ubuntu GDM login screen
background photo. Pick a photo, tweak fit mode, darken, blur, zoom
and position with a live preview, then apply: the result is baked
into a 2560x1440 JPEG and installed by the narrow privileged helper
.BR hk-login-screen-helper (1)
via a passwordless sudoers rule limited to three fixed commands.
The previous background and the Ubuntu default can be restored from
the app at any time.
""")
man2 = man("hk-login-screen-helper", "privileged helper for HK Login Screen",
""".RB [ apply | restore-merlin | restore-ubuntu ]
.SH DESCRIPTION
Root-owned helper for
.BR hk-login-screen (1).
Takes no user-supplied paths. 
.B apply
copies the fixed staged JPEG (~/.cache/hk-login-screen/staged.jpg,
validated as JPEG) to /usr/share/backgrounds/hk-login-screen.jpg
and points the GDM greeter at it;
.B restore-merlin
points GDM back to the saved pre-app background;
.B restore-ubuntu
removes the custom background URI (Ubuntu default). Normally run
only through the package's narrow sudoers rule.
""")
for name, text in [("hk-login-screen.1", man1), ("hk-login-screen-helper.1", man2)]:
    p = ROOT/f"usr/share/man/man1/{name}.gz"
    p.parent.mkdir(parents=True, exist_ok=True)
    with gzip.GzipFile(filename="", mode="wb", fileobj=open(p,"wb"), mtime=0) as gz:
        gz.write(text.encode())
    p.chmod(0o644)

# --- maintainer scripts ---
postinst = """#!/bin/sh
# HK Login Screen postinst: narrow sudoers rule + GDM greeter backup,
# mirroring install.sh (deb layout: helper in /usr/bin).
set -e

case "$1" in
  configure)
    # Who may run the three fixed helper commands passwordless?
    # Prefer the user who ran sudo apt/dpkg; fall back to the sudo
    # group (already full sudoers) when installed without SUDO_USER,
    # e.g. from a software centre running as root.
    target=""
    if [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
      case "$SUDO_USER" in
        *[!a-z0-9_-]*|[0-9-]*) target="" ;;
        *) target="$SUDO_USER" ;;
      esac
      # Only grant to a real, non-system account.
      if [ -n "$target" ]; then
        uid=$(id -u "$target" 2>/dev/null || echo 0)
        { [ "$uid" -ge 1000 ] && [ "$uid" -lt 60000 ]; } 2>/dev/null || target=""
      fi
    fi
    if [ -n "$target" ]; then
      who="$target"
    else
      who="%sudo"
    fi

    # Write via a temp name sudo ignores (contains a dot), validate,
    # then move into place atomically. Mode 0440 root:root.
    tmp=/etc/sudoers.d/.hk-login-screen.tmp.$$
    trap 'rm -f "$tmp"' EXIT HUP INT TERM
    printf '%s ALL=(root) NOPASSWD: /usr/bin/hk-login-screen-helper apply, /usr/bin/hk-login-screen-helper restore-merlin, /usr/bin/hk-login-screen-helper restore-ubuntu\\n' "$who" > "$tmp"
    chmod 0440 "$tmp"
    if command -v visudo >/dev/null 2>&1; then
      visudo -cf "$tmp" >/dev/null
    fi
    mv "$tmp" /etc/sudoers.d/hk-login-screen
    trap - EXIT HUP INT TERM

    # Remember the pre-app login background so "Restore previous"
    # works; back up the greeter config once. All guarded: a system
    # without GDM must still install cleanly.
    greeter=/etc/gdm3/greeter.dconf-defaults
    if [ -f "$greeter" ]; then
      mkdir -p /etc/hk-login-screen
      if [ ! -f /etc/hk-login-screen/original-uri ]; then
        uri=$(sed -n "s/^background-picture-uri='\\([^']*\\)'.*/\\1/p" "$greeter" | head -n 1)
        if [ -n "$uri" ]; then
          printf '%s\\n' "$uri" > /etc/hk-login-screen/original-uri
        fi
      fi
      if [ ! -f "$greeter.hk-backup" ]; then
        cp -a "$greeter" "$greeter.hk-backup"
      fi
    fi

    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
      gtk-update-icon-cache -q /usr/share/icons/hicolor 2>/dev/null || true
    fi
    ;;
esac

exit 0
"""
prerm = """#!/bin/sh
# HK Login Screen prerm: on remove (not upgrade), restore the
# previous login background first, mirroring uninstall.sh.
set -e

case "$1" in
  remove|deconfigure)
    greeter=/etc/gdm3/greeter.dconf-defaults
    if [ -x /usr/bin/hk-login-screen-helper ] && [ -f "$greeter" ]; then
      if ! /usr/bin/hk-login-screen-helper restore-merlin 2>/dev/null; then
        # Previous background unknown/missing: if GDM still points at
        # our staged image (deleted in postrm), fall back to the
        # Ubuntu default instead of leaving a dangling URI.
        if grep -q "hk-login-screen.jpg" "$greeter" 2>/dev/null; then
          /usr/bin/hk-login-screen-helper restore-ubuntu 2>/dev/null || true
        fi
      fi
    fi
    ;;
esac

exit 0
"""
postrm = """#!/bin/sh
# HK Login Screen postrm: remove the sudoers rule and staged GDM
# background (packaged files are removed by dpkg itself). Mirrors
# uninstall.sh: original-uri + greeter backup are kept on remove
# and dropped only on purge.
set -e

case "$1" in
  remove|purge)
    rm -f /etc/sudoers.d/hk-login-screen
    rm -f /usr/share/backgrounds/hk-login-screen.jpg
    rm -f /usr/share/backgrounds/hk-login-screen.jpg.tmp
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
      gtk-update-icon-cache -q /usr/share/icons/hicolor 2>/dev/null || true
    fi
    ;;
esac

case "$1" in
  purge)
    rm -rf /etc/hk-login-screen
    rm -f /etc/gdm3/greeter.dconf-defaults.hk-backup
    ;;
esac

exit 0
"""
put("DEBIAN/postinst", postinst, 0o755)
put("DEBIAN/prerm", prerm, 0o755)
put("DEBIAN/postrm", postrm, 0o755)

installed_kb = int(subprocess.check_output(
    ["du","-sk",str(ROOT/"usr")]).split()[0])
control = f"""Package: hk-login-screen
Version: 1.2.0
Section: utils
Priority: optional
Architecture: all
Maintainer: Hesham Kholef <heshamkholef@gmail.com>
Installed-Size: {installed_kb}
Depends: python3, python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1, gir1.2-gdkpixbuf-2.0, python3-pil, sudo
Recommends: gdm3
Homepage: https://www.hotshells.net
Description: Change the Ubuntu (GDM) login screen background photo
 HK Login Screen is a small, clean GTK4/libadwaita app to change the
 Ubuntu GDM login screen background photo: pick a photo, tweak fit
 mode, darken, blur, zoom and position with a live preview, and
 apply in one click. The previous background or the Ubuntu default
 can be restored anytime.
 .
 Changing the GDM background needs root, so the package installs a
 root-owned helper plus a narrowly-scoped sudoers rule allowing
 exactly three fixed helper commands (apply, restore-merlin,
 restore-ubuntu) passwordless; the helper takes no user-supplied
 paths.
"""
put("DEBIAN/control", control)

for d in [ROOT, *ROOT.rglob("*")]:
    if d.is_dir(): d.chmod(0o755)
OUT.parent.mkdir(parents=True, exist_ok=True)
subprocess.run(["dpkg-deb","--root-owner-group","--build",str(ROOT),str(OUT)], check=True)
print("built", OUT, OUT.stat().st_size)
