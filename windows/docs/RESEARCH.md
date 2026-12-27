# Windows lock screen APIs — research notes (2026-12-27)

Goal: set the current user's lock screen photo from an unpackaged
desktop app, per-user, no admin, no hacks.

## Chosen route (supported WinRT, user context)

- `Windows.System.UserProfile.UserProfilePersonalizationSettings`
  - `IsSupported()`, `Current()`,
    `TrySetLockScreenImageAsync(StorageFile) -> IAsyncOperation<bool>`
  - Microsoft Learn: attempts to set the image as lock screen
    background; note "when you set an image more than once, the new
    image file must have a different name than the previously set
    image" → we stage a uniquely-named JPEG per Apply.
  - https://learn.microsoft.com/en-us/uwp/api/windows.system.userprofile.userprofilepersonalizationsettings.trysetlockscreenimageasync?view=winrt-26100
- Fallback: `Windows.System.UserProfile.LockScreen`
  - `SetImageFileAsync(IStorageFile)`, `OriginalImageFile` (Uri),
    `GetImageStream()`. Desktop Extension SDK since Win10 10240.
  - https://learn.microsoft.com/en-us/uwp/api/windows.system.userprofile.lockscreen?view=winrt-28000
- `Windows.Storage.StorageFile.GetFileFromPathAsync(path)` to wrap the
  staged JPEG. Plain path required (no `\\?\` prefix).
- Evidence this works unpackaged in user context: long-standing
  PowerShell scripts (run as the logged-on user) call
  `[Windows.System.UserProfile.LockScreen]::SetImageFileAsync(...)`
  successfully; e.g. NinjaOne/Jos Lieben lock-screen scripts. The
  machine-wide PersonalizationCSP registry route in those same
  scripts is the admin/IT path — rejected here.

## Rejected routes

- **HKLM PersonalizationCSP / `SystemProtectedUserData\<SID>\...\LockScreen`**
  registry writes: machine-wide, admin, can lock users out of changing
  it ("some settings are managed by your organization"). No.
- **Replacing files in `C:\Windows\Web\Screen` or SystemData cache**:
  system-file tampering, breaks on updates, needs ownership hacks. No.
- **Group Policy / `DisableLogonBackgroundImage`** (HKLM Policies):
  admin-only machine policy; only controls whether the sign-in screen
  reuses the lock picture. No.

## Lock screen vs sign-in screen

- Lock screen = clock/photo screen (Win+L / wake / start).
- Sign-in screen = PIN/password/Hello prompt.
- Per-user toggle: Settings > Personalization > Lock screen >
  "Show the lock screen background picture on the sign-in screen"
  (default on → sign-in reuses the lock picture, blurred by Windows).
  Per-user registry backing is under the protected
  `SystemProtectedUserData\<SID>\AnyoneRead\LockScreen`
  (`HideLogonBackgroundImage`) — not a supported write target, so the
  app links to Settings instead of writing it.
- No supported API sets a *different* sign-in-only picture per user.

## Restore semantics / limits

- **Previous**: `LockScreen.OriginalImageFile` Uri → copy to
  `%APPDATA%\HKLoginScreen\previous.jpg` before first Apply (only
  when it is a readable `file://` path; Spotlight images may not be).
  `--check` prints the Uri so the test run shows what hk-pc exposes.
- **Windows default**: copy `C:\Windows\Web\Screen\img100.jpg`
  (fallbacks img101–104) to a unique staged name and set it.
- Applying any picture switches background type Spotlight/Slideshow →
  Picture. Restoring Spotlight itself is a Settings choice; the app
  opens `ms-settings:lockscreen` for that. This is disclosed in UI
  status text + README, not hidden.
- Managed/work PCs may block personalization by policy;
  `IsSupported()` / a `false` return surfaces as an honest error.

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net

## v3 fix (1.0.2, 2026-12-27): sign-in switch actually flipped

Hesham's test: lock changed, sign-in did not -> his
"Show lock screen background on sign-in" was off (or policy-blocked).
Apply now, after the WinRT lock set:
1. Reads HideLogonBackgroundImage (per-user SID key) + policy
   DisableLogonBackgroundImage; backs previous values up to
   %APPDATA%\HKLoginScreen\signin-backup.txt (once).
2. Sets Hide=0; deletes a blocking policy value (=1) instead of
   setting 0, so the Settings toggle works again afterwards.
3. Tries unelevated via reg.exe; on access-denied re-launches self
   elevated (--enable-signin-bg, one UAC prompt), waits, reads
   signin-fix-result.txt, verifies by re-reading both values.
--check now reports the sign-in switch state + SID. Sources:
ElevenForum/Winaero/GeekRewind guides (2026) for both value names,
semantics (0=show,1=hide) and policy override behaviour.

## v4 (1.0.3): separate Set lock / Set login buttons — honest Windows limit

Researched 2026-12-27: Windows 11 has ONE shared lock/sign-in picture.
Sign-in either reuses the lock picture (blurred, HideLogonBackgroundImage=0)
or shows plain/default (Hide=1 / DisableLogonBackgroundImage policy).
PersonalizationCSP LockScreenImagePath and the Enterprise "Force a
specific default lock screen and logon image" policy also set the same
image for both screens. No supported API/registry value sets a different
sign-in-only picture; replacing C:\Windows\Web\Screen\img100.jpg or the
SystemData LockScreen cache is system-file tampering, rejected.

V4 UI therefore: Select photo; **Set lock screen** = photo on lock +
sign-in reuse OFF (login plain); **Set login screen** = photo + reuse ON
(login shows it blurred; lock shares it — stated in-app); **Reset
default** = img100 + reuse ON. Windows Lock Screen Settings button removed.


## v6 fix (1.0.5): reuse ON again

Hesham restart test of v5: empty login/lock screen. Root cause: v5
`apply_lock` called `set_signin_background(false)`, writing
`HideLogonBackgroundImage=1` — by design that makes sign-in plain/
empty, and at restart the first screen he meets is sign-in, so it
looked like no photo at all. Staged image path/cache was unchanged
from v3, which had worked on reboot. Fix: **Set lock screen now sets
photo + reuse ON** (`HideLogonBackgroundImage=0`, blocking policy
removed, one UAC if needed), reads back `OriginalImageFile` for
verification, and Reset default already restored img100 + reuse ON.
Simple UI kept: Select photo / Set lock screen / Reset default.

## v7 fix (1.0.6): clear sign-in, no Windows acrylic blur

Hesham v6 test: photo worked but sign-in was 100% blurred even with
app Blur = 0. That blur is Windows' own acrylic effect on the sign-in
screen, independent of the baked photo. Fix: "Clear sign-in (no
Windows blur)" option, default ON, persisted in state.txt. Set lock
screen writes `DisableAcrylicBackgroundOnLogon=1` under
`HKLM\SOFTWARE\Policies\Microsoft\Windows\System` (the "Show clear
logon background" policy value; same HKLM/UAC-once route as the
sign-in reuse switch, previous value backed up in signin-backup.txt,
read back for verification). Unticking + Set deletes the value;
Reset default also deletes it, restoring the Windows blur. Lock
screen itself was already clear and is unchanged. Some guides say
Win+L is enough, others a restart — TESTING says restart once if
sign-in still blurs. Sources: gHacks / Windows Central / How-To Geek
guides for DisableAcrylicBackgroundOnLogon semantics (1 = clear,
0/absent = default blur).
