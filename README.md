# HK Login Screen 🐉

A small, clean app to change your **Ubuntu (GDM) login screen background photo** — pick a photo, tweak it, one click, done.

![HK Login Screen](docs/screenshot.png)

## Features

- 📷 Photo picker (JPG / PNG / WebP), defaults to `~/Pictures`
- 🎛️ **Real options**, with live preview:
  - **Fit mode** — Fill / Fit (blurred backdrop) / Center
  - **Darken slider** — keeps the login box readable
  - **Blur slider**
  - **Zoom** and **Position X/Y** for framing
- ✅ One-click **Apply** — options are baked into a 2560×1440 JPEG
- 🐉 **Restore previous** background, or **Ubuntu default**, anytime
- ★ Favorites + recent photos, remembered between runs
- 🌑 Dark GTK4 / libadwaita UI

> Photo only — GDM natively supports a background photo, not video.
> Video login hacks break on updates and can freeze the login screen.

## Requirements

- Ubuntu with GDM (tested on Ubuntu 26.10, GDM 51)
- Python 3, PyGObject (GTK4 + libadwaita), Pillow — all preinstalled on Ubuntu desktop

## Install

```bash
git clone <repo-url> hk-login-screen
cd hk-login-screen
sudo ./install.sh
```

Then open **HK Login Screen** from the app grid.

## Usage

1. Choose a photo (or click a recent/favorite).
2. Adjust fit / darken / blur / zoom / position — preview updates live.
3. **Apply as Login Screen**. Lock or log out to see it.
4. Restore buttons bring back your previous background or Ubuntu's default.

## How the privileged helper works

Changing the GDM background requires root. Instead of asking for your
password every time, the installer adds a **narrowly-scoped sudoers rule**
(`/etc/sudoers.d/hk-login-screen`) allowing your user to run exactly three
fixed commands, passwordless:

```
hk-login-screen-helper apply | restore-merlin | restore-ubuntu
```

The root-owned helper (`/usr/local/bin/hk-login-screen-helper`) takes **no
user-supplied paths**: `apply` copies one fixed staged JPEG
(`~/.cache/hk-login-screen/staged.jpg`, validated as JPEG) to
`/usr/share/backgrounds/hk-login-screen.jpg` and updates
`background-picture-uri` in `/etc/gdm3/greeter.dconf-defaults`
(backup kept as `greeter.dconf-defaults.hk-backup`). Your pre-app
background URI is saved in `/etc/hk-login-screen/original-uri` for restore.

## Uninstall

```bash
sudo ./uninstall.sh
```

Restores your previous login background, then removes app, helper,
desktop entry, icon, and the sudoers rule.

## License

MIT — Hesham Kholef / HK Media. See [LICENSE](LICENSE).

## Branding

The HeshamKholef logo in the app footer (assets/logo.png.b64) is HK Media branding, included by the author. Forks should replace it with their own.

---

<p align="center">Made with ❤️ by HotShells WSP · Website: <a href="https://www.hotshells.net">https://www.hotshells.net</a>a></p>p>

