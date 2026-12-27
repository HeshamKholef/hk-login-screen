# HK Login Screen 🐉

A small, clean app to change your **login / lock screen background photo** —
pick a photo, tweak it, one click, done. Now for **Windows and Ubuntu (GDM)**.

![HK Login Screen](docs/screenshot.png)

## Download v1.2.0

- 🪟 **Windows:** `HKLoginScreen-Setup-1.2.0.exe` — wizard installer
  (Welcome → License agree → Readme → Location → Install → Finish),
  per-user, no admin needed. Unsigned: SmartScreen → “More info” → “Run anyway”.
- 🐧 **Ubuntu / Debian:** `hk-login-screen_1.2.0_all.deb` —
  `sudo apt install ./hk-login-screen_1.2.0_all.deb`

Get both from the [Releases](https://github.com/HeshamKholef/hk-login-screen/releases)
page or [heshamkholef.com/downloads](https://www.heshamkholef.com/downloads).

## Features

- 📷 Photo picker (JPG / PNG / WebP, plus BMP / GIF on Windows)
- 🎛️ **Real options**, with live preview:
  - **Fit mode** — Fill / Fit (blurred backdrop) / Center
  - **Darken slider** — keeps the clock / login box readable
  - **Blur slider**
  - **Zoom** and **Position X/Y** for framing
- ✅ One-click **Apply** — options are baked into a 2560×1440 JPEG
- 🐉 **Restore previous** background, or the **system default**, anytime
- 🌑 Dark HK UI, rectangular curved buttons, transparent H logo

### Windows extras

- Lock screen photo also shows behind sign-in, with **Clear sign-in
  (no Windows blur)** on by default — Windows adds its own acrylic blur
  behind the PIN/password prompt; this turns it off so sign-in is clear
  like the lock screen (Reset default restores the Windows blur).
- Source in [`windows/`](windows/) (Rust + egui). See
  [`windows/README.md`](windows/README.md).

### Ubuntu (GDM) notes

- Photo only — GDM natively supports a background photo, not video.
- Changing the GDM background requires root, so the installer adds a
  **narrowly-scoped sudoers rule** allowing exactly three fixed helper
  commands (`apply | restore-merlin | restore-ubuntu`), no user-supplied
  paths. Uninstall restores your previous background and removes
  app, helper, desktop entry, icon, and the sudoers rule.
- From source: `git clone https://github.com/HeshamKholef/hk-login-screen.git && cd hk-login-screen && sudo ./install.sh`

## License

MIT — Hesham Kholef / HK Media. See [LICENSE](LICENSE).

<p align="center">Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net</p>
