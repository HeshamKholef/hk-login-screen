# HK Login Screen 1.2.0 — Windows build

Final release build. Verified by Hesham on hk-pc (v1.0.6 test:
lock + sign-in photo, clear sign-in checkbox) before the 1.2.0 bump.

## App

Rust + eframe/egui (glow), same stack as HK Live Wallpaper v8.
Cross-compiled from Linux:

```sh
export PATH=$HOME/.cargo/bin:$HOME/workspace/tools/mingw-shim:$HOME/workspace/tools/zig/zig-x86_64-linux-0.15.2:$PATH
cargo zigbuild --release --target x86_64-pc-windows-gnu --offline
# -> target/x86_64-pc-windows-gnu/release/HKLoginScreen.exe
```

`build.rs` embeds the transparent H icon + version info via `zig rc`
(`packaging/windows/app.rc`) when zig is present.

Lock screen route: WinRT `UserProfilePersonalizationSettings.
TrySetLockScreenImageAsync`, fallback `LockScreen.SetImageFileAsync`
(see `docs/RESEARCH.md`). Per-user, no admin, no registry writes.

## Installer

NSIS Modern UI 2 wizard mirroring HK Live Wallpaper v2: Welcome →
License (agree checkbox) → Readme → Install Location → Progress →
Finish (launch + readme). Per-user (`RequestExecutionLevel user`),
default `%LOCALAPPDATA%\HKLoginScreen`, Desktop + Start Menu
shortcuts with versioned icon name (cache-bust), uninstaller in
Settings > Apps (HKCU). Preserves `%APPDATA%\HKLoginScreen`;
never changes the current lock picture.

```sh
# payload = HKLoginScreen.exe + HKLoginScreen.ico
export NSISDIR=<extracted nsis>/usr/share/nsis
makensis -DPAYLOAD_DIR=$PWD/packaging/windows/payload \
         -DTEXT_DIR=$PWD/packaging/windows/installer \
         -DOUTFILE=HKLoginScreen-Setup-1.2.0.exe \
         packaging/windows/installer/HKLoginScreen.nsi
```

MakeNSIS v3.09-4 (Ubuntu noble `nsis` + `nsis-common`, extracted
without sudo — same as HK Live Wallpaper v2).

Silent: `HKLoginScreen-Setup-1.2.0.exe /S` (optional `/D=C:\Folder`
last). Uninstall: Settings > Apps, or `Uninstall.exe /S`.
Unsigned: SmartScreen may warn ("More info" → "Run anyway").

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net
