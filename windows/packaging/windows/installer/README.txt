HK Login Screen 1.2.0
=====================

Simple Windows lock screen photo app by HotShells WSP.

HOW TO USE
----------
1. Select photo...
2. Tweak Fill/Fit/Center, Darken, Blur, Zoom, Position (live preview).
   Leave "Clear sign-in (no Windows blur)" ON (default) for a clear
   photo on both the lock screen and the sign-in screen.
3. Set lock screen (approve the admin prompt if asked). Win+L, then
   click/key: the photo should be CLEAR on lock AND sign-in.
   If sign-in still blurs, restart once and check again.
4. Reset default brings back the stock Windows lock picture and the
   normal Windows sign-in blur.

Windows note: lock and sign-in share one picture in Windows. Windows
adds its own acrylic blur behind the PIN/password prompt on the
sign-in screen. "Clear sign-in" sets
DisableAcrylicBackgroundOnLogon=1 (HKLM policy, one admin/UAC prompt
if needed, previous values backed up) so the sign-in photo is clear
like the lock screen. Untick it + Set lock screen to restore the
Windows blur; Reset default also restores it.

Install: HKLoginScreen-Setup-1.2.0.exe (per-user, no admin for the
install itself, wizard Welcome -> License agree -> Readme ->
Location -> Install -> Finish). Uninstall from Windows Settings >
Apps; your settings and lock picture are kept.
Unsigned: SmartScreen may warn - "More info" -> "Run anyway".
Or run the portable HKLoginScreen.exe.

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net
