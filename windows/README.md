# HK Login Screen — Windows 🐉

A small, clean app to change your **Windows lock screen photo** — pick a
photo, tweak it, one click, done. Windows companion to the Ubuntu (GDM)
[HK Login Screen](https://github.com/HeshamKholef/hk-login-screen) v1.2.0.

> **Version 1.2.0** — verified by Hesham on his PC (lock + sign-in
> photo, clear sign-in).

## Features

- 📷 Photo picker (JPG / PNG / WebP / BMP / GIF)
- 🎛️ **Real options**, with live preview (mock lock-screen clock included):
  - **Fit mode** — Fill / Fit (blurred backdrop) / Center
  - **Darken slider** — keeps the clock readable
  - **Blur slider** (baked into the photo; separate from Windows sign-in blur)
  - **Clear sign-in (no Windows blur)** — on by default; Windows adds its own acrylic blur behind the PIN/password prompt even when Blur is 0, this sets `DisableAcrylicBackgroundOnLogon=1` so sign-in is clear like the lock screen (Reset default restores the Windows blur)
  - **Zoom** and **Position X/Y** for framing
- ✅ One-click **Apply as Lock Screen** — options are baked into a
  2560×1440 JPEG, then set through the supported per-user WinRT API
- 🐉 **Restore Previous** (saved automatically before your first Apply)
  or **Windows Default**, anytime
- 🌑 Dark HK UI, rectangular curved buttons, transparent H logo
- 🔒 **Per-user only: no administrator rights, no registry hacks, no
  system files touched**

## Lock screen vs sign-in screen (important)

Windows has two screens:

- **Lock screen** — the clock/photo screen you see after Win+L, wake,
  or start.
- **Sign-in screen** — the PIN/password/Windows Hello prompt after it.

This app sets the **lock screen picture**. By default Windows also
reuses that picture behind the sign-in prompt (Settings >
Personalization > Lock screen > *“Show the lock screen background
picture on the sign-in screen”*), so your photo normally appears on
both. There is **no supported per-user API for a different
sign-in-only picture** — the only switches are that toggle (per-user,
in Settings) and an admin-only machine policy
(`DisableLogonBackgroundImage`), which this app deliberately does not
touch.

Applying a picture also switches the lock screen background type from
**Windows Spotlight / Slideshow to Picture**. “Windows Default”
restores the default picture; to return to Spotlight, pick it again in
Settings > Personalization > Lock screen (the app has a button that
opens that page).

## How it works

1. Your options are baked into a uniquely-named 2560×1440 JPEG in
   `%APPDATA%\HKLoginScreen\` (Microsoft notes re-setting with the same
   file name as last time fails, so every Apply uses a fresh name).
2. It is set with
   `UserProfilePersonalizationSettings.TrySetLockScreenImageAsync`,
   falling back to `LockScreen.SetImageFileAsync` — the supported
   WinRT route, in your user context, no elevation.
3. Before the first Apply, the current lock image is copied to
   `%APPDATA%\HKLoginScreen\previous.jpg` when Windows exposes it as a
   readable file, so **Restore Previous** can bring it back.

Settings/recents live in `%APPDATA%\HKLoginScreen\state.txt` and are
kept across install/upgrade/uninstall.

## Install

Run `HKLoginScreen-Setup-1.2.0.exe` — a per-user NSIS wizard
(Welcome → License agree → Readme → Location → Install → Finish),
default `%LOCALAPPDATA%\HKLoginScreen`, Desktop + Start Menu shortcuts,
uninstaller in Settings > Apps. No admin needed. Silent:
`HKLoginScreen-Setup-1.2.0.exe /S`. Or just run the portable
`HKLoginScreen.exe` from the zip.

Unsigned: SmartScreen may warn — “More info” → “Run anyway”.

## Command line

```
HKLoginScreen.exe --check             report WinRT support + current lock image (changes nothing)
HKLoginScreen.exe --set <photo>       bake default options and set
HKLoginScreen.exe --restore-previous
HKLoginScreen.exe --restore-default
```

## Build

```sh
cargo zigbuild --release --target x86_64-pc-windows-gnu
# installer (needs makensis):
makensis -DPAYLOAD_DIR=packaging/windows/payload \
         -DTEXT_DIR=packaging/windows/installer \
         -DOUTFILE=HKLoginScreen-Setup-1.2.0.exe \
         packaging/windows/installer/HKLoginScreen.nsi
```

## License

MIT — Hesham Kholef / HK Media. See [LICENSE](LICENSE).

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net
