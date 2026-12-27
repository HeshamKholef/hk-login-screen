//! HK Login Screen for Windows 1.2.0.
//!
//! Sets the current user's Windows lock screen photo through the
//! supported per-user WinRT APIs — no administrator rights, no
//! registry hacks, no system files touched:
//!   1. `UserProfilePersonalizationSettings.TrySetLockScreenImageAsync`
//!   2. fallback: `LockScreen.SetImageFileAsync`
//! (the same route PowerShell scripts use in user context).
//!
//! Windows note: the *lock screen* (clock/photo screen) and the
//! *sign-in screen* (PIN/password prompt) are separate. Sign-in only
//! reuses the lock picture when "Show the lock screen background
//! picture on the sign-in screen" is ON — Hesham's PC had it off, so
//! v1/v2 changed lock only. Apply now also turns that switch on:
//! HideLogonBackgroundImage=0 under the user's SystemProtectedUserData
//! LockScreen key, and removes a blocking DisableLogonBackgroundImage
//! machine policy if present (previous values backed up first). Those
//! are HKLM writes: tried directly, and if Windows denies them the app
//! re-launches itself once elevated (one UAC prompt) to finish. There
//! is still no API for a *different* sign-in-only picture — sign-in
//! shows the same photo. Windows normally adds its own acrylic
//! blur on sign-in (independent of the app Blur slider, even at 0);
//! "Clear sign-in" (default on) sets DisableAcrylicBackgroundOnLogon=1
//! under HKLM Policies\...\System so sign-in is clear like the lock.
//!
//! Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{channel, Receiver, Sender};

use eframe::egui::{
    self, pos2, vec2, Align, Color32, CornerRadius, FontFamily, FontId, Layout, Rect, RichText,
    Sense, Stroke, Ui,
};
use image::{imageops::FilterType, DynamicImage, GenericImageView, ImageBuffer, Rgb};

const VERSION: &str = "1.2.0";
const FOOTER: &str = "Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net";
const RENDER_W: u32 = 2560;
const RENDER_H: u32 = 1440;

// HK dark palette (same family as HK Live Wallpaper).
const INK: Color32 = Color32::from_rgb(0x0d, 0x0f, 0x14);
const PANEL: Color32 = Color32::from_rgb(0x15, 0x18, 0x21);
const CARD: Color32 = Color32::from_rgb(0x1c, 0x21, 0x2c);
const EDGE: Color32 = Color32::from_rgb(0x2b, 0x32, 0x42);
const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf4, 0xf8);
const MUTED: Color32 = Color32::from_rgb(0x9a, 0xa3, 0xb5);
const ORANGE: Color32 = Color32::from_rgb(0xe0, 0x62, 0x0e);
const ORANGE_HI: Color32 = Color32::from_rgb(0xf0, 0x76, 0x1e);
const DARK_ON_ACCENT: Color32 = Color32::from_rgb(0x1a, 0x0e, 0x04);
const GREEN: Color32 = Color32::from_rgb(0x3d, 0xd6, 0x8a);

// ---------------------------------------------------------------- state

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fit {
    Fill,
    Fit,
    Center,
}

impl Fit {
    fn as_str(self) -> &'static str {
        match self {
            Fit::Fill => "fill",
            Fit::Fit => "fit",
            Fit::Center => "center",
        }
    }
    fn from_str(s: &str) -> Fit {
        match s {
            "fit" => Fit::Fit,
            "center" => Fit::Center,
            _ => Fit::Fill,
        }
    }
}

#[derive(Clone)]
struct Options {
    fit: Fit,
    darken: f32, // 0..80 %
    blur: f32,   // 0..40
    zoom: f32,   // 100..250 %
    posx: f32,   // 0..100 %
    posy: f32,   // 0..100 %
    clear_signin: bool, // DisableAcrylicBackgroundOnLogon (default on)
}

impl Default for Options {
    fn default() -> Self {
        Options { fit: Fit::Fill, darken: 15.0, blur: 0.0, zoom: 100.0, posx: 50.0, posy: 50.0, clear_signin: true }
    }
}

fn app_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("HKLoginScreen")
    } else {
        std::env::temp_dir().join("HKLoginScreen")
    }
}

struct State {
    options: Options,
    last: Option<PathBuf>,
    recent: Vec<PathBuf>,
}

impl State {
    fn load() -> State {
        let mut st = State { options: Options::default(), last: None, recent: Vec::new() };
        if let Ok(text) = std::fs::read_to_string(app_dir().join("state.txt")) {
            for line in text.lines() {
                let Some((k, v)) = line.split_once('=') else { continue };
                match k {
                    "fit" => st.options.fit = Fit::from_str(v),
                    "darken" => st.options.darken = v.parse().unwrap_or(15.0),
                    "blur" => st.options.blur = v.parse().unwrap_or(0.0),
                    "zoom" => st.options.zoom = v.parse().unwrap_or(100.0),
                    "posx" => st.options.posx = v.parse().unwrap_or(50.0),
                    "posy" => st.options.posy = v.parse().unwrap_or(50.0),
                    "clear_signin" => st.options.clear_signin = v != "0",
                    "last" if !v.is_empty() => st.last = Some(PathBuf::from(v)),
                    "recent" if !v.is_empty() => st.recent.push(PathBuf::from(v)),
                    _ => {}
                }
            }
        }
        st
    }

    fn save(&self) {
        let dir = app_dir();
        let _ = std::fs::create_dir_all(&dir);
        let o = &self.options;
        let mut s = format!(
            "fit={}\ndarken={}\nblur={}\nzoom={}\nposx={}\nposy={}\nclear_signin={}\nlast={}\n",
            o.fit.as_str(),
            o.darken,
            o.blur,
            o.zoom,
            o.posx,
            o.posy,
            if o.clear_signin { 1 } else { 0 },
            self.last.as_deref().map(|p| p.display().to_string()).unwrap_or_default()
        );
        for r in &self.recent {
            s.push_str(&format!("recent={}\n", r.display()));
        }
        let _ = std::fs::write(dir.join("state.txt"), s);
    }
}

// ---------------------------------------------------------------- render

/// Bake fit/darken/blur/zoom/position into a w×h RGB image.
/// Mirrors the Linux HK Login Screen render().
fn render(src: &DynamicImage, w: u32, h: u32, o: &Options) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    let zoom = (o.zoom / 100.0).max(1.0);
    let (iw, ih) = src.dimensions();
    let mut canvas: ImageBuffer<Rgb<u8>, Vec<u8>> = match o.fit {
        Fit::Fill => {
            let scale = (w as f32 / iw as f32).max(h as f32 / ih as f32) * zoom;
            let nw = ((iw as f32 * scale).round() as u32).max(w);
            let nh = ((ih as f32 * scale).round() as u32).max(h);
            let big = src.resize_exact(nw, nh, FilterType::Triangle).to_rgb8();
            let x = ((nw - w) as f32 * o.posx / 100.0).round() as u32;
            let y = ((nh - h) as f32 * o.posy / 100.0).round() as u32;
            image::imageops::crop_imm(&big, x.min(nw - w), y.min(nh - h), w, h).to_image()
        }
        Fit::Fit => {
            // Blurred, dimmed backdrop + whole photo on top.
            let scale = (w as f32 / iw as f32).max(h as f32 / ih as f32);
            let nw = ((iw as f32 * scale).round() as u32).max(w);
            let nh = ((ih as f32 * scale).round() as u32).max(h);
            let big = src.resize_exact(nw, nh, FilterType::Triangle).to_rgb8();
            let bg = image::imageops::crop_imm(&big, (nw - w) / 2, (nh - h) / 2, w, h).to_image();
            let mut bg = image::imageops::fast_blur(&bg, (w as f32 / 28.0).max(4.0));
            for p in bg.pixels_mut() {
                for c in &mut p.0 {
                    *c = (*c as f32 * 0.55) as u8;
                }
            }
            let scale = (w as f32 / iw as f32).min(h as f32 / ih as f32) * zoom;
            let fw = ((iw as f32 * scale).round() as u32).max(1);
            let fh = ((ih as f32 * scale).round() as u32).max(1);
            let fg = src.resize_exact(fw, fh, FilterType::Triangle).to_rgb8();
            let x = ((w as i64 - fw as i64) as f32 * o.posx / 100.0).round() as i64;
            let y = ((h as i64 - fh as i64) as f32 * o.posy / 100.0).round() as i64;
            image::imageops::overlay(&mut bg, &fg, x, y);
            bg
        }
        Fit::Center => {
            let mut bg = ImageBuffer::from_pixel(w, h, Rgb([12, 12, 18]));
            let fw = ((iw as f32 * zoom).round() as u32).max(1);
            let fh = ((ih as f32 * zoom).round() as u32).max(1);
            let fg = src.resize_exact(fw, fh, FilterType::Triangle).to_rgb8();
            let x = ((w as i64 - fw as i64) as f32 * o.posx / 100.0).round() as i64;
            let y = ((h as i64 - fh as i64) as f32 * o.posy / 100.0).round() as i64;
            image::imageops::overlay(&mut bg, &fg, x, y);
            bg
        }
    };
    if o.blur > 0.0 {
        canvas = image::imageops::fast_blur(&canvas, o.blur / 2.0 * (w as f32 / 800.0));
    }
    if o.darken > 0.0 {
        let keep = 1.0 - (o.darken / 100.0).clamp(0.0, 0.95);
        for p in canvas.pixels_mut() {
            for c in &mut p.0 {
                *c = (*c as f32 * keep) as u8;
            }
        }
    }
    canvas
}

fn save_jpeg(img: &ImageBuffer<Rgb<u8>, Vec<u8>>, path: &Path) -> Result<(), String> {
    let mut buf = std::io::Cursor::new(Vec::new());
    let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 92);
    img.write_with_encoder(enc).map_err(|e| e.to_string())?;
    std::fs::write(path, buf.into_inner()).map_err(|e| e.to_string())
}

// ------------------------------------------------------- WinRT lock screen

#[cfg(windows)]
mod winrt {
    use std::path::{Path, PathBuf};
    use windows::core::HSTRING;
    use windows::Storage::StorageFile;
    use windows::System::UserProfile::{LockScreen, UserProfilePersonalizationSettings};

    pub fn is_supported() -> Result<bool, String> {
        UserProfilePersonalizationSettings::IsSupported().map_err(|e| e.to_string())
    }

    /// Current lock screen original image URI (for --check / previous save).
    pub fn original_uri() -> Result<String, String> {
        let uri = LockScreen::OriginalImageFile().map_err(|e| e.to_string())?;
        uri.AbsoluteUri().map(|s| s.to_string()).map_err(|e| e.to_string())
    }

    /// Set the lock screen image. Primary: TrySetLockScreenImageAsync;
    /// fallback: LockScreen.SetImageFileAsync. Returns which route worked.
    pub fn set_lock_image(path: &Path) -> Result<&'static str, String> {
        let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        // canonicalize adds \\?\ — WinRT wants a plain path.
        let plain = abs.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(plain.as_str()))
            .and_then(|op| op.join())
            .map_err(|e| format!("GetFileFromPathAsync: {e}"))?;

        let mut errors = String::new();
        match UserProfilePersonalizationSettings::Current()
            .and_then(|s| s.TrySetLockScreenImageAsync(&file))
            .and_then(|op| op.join())
        {
            Ok(true) => return Ok("UserProfilePersonalizationSettings.TrySetLockScreenImageAsync"),
            Ok(false) => errors.push_str("TrySetLockScreenImageAsync returned false"),
            Err(e) => errors.push_str(&format!("TrySetLockScreenImageAsync: {e}")),
        }
        match LockScreen::SetImageFileAsync(&file).and_then(|op| op.join()) {
            Ok(()) => Ok("LockScreen.SetImageFileAsync (fallback)"),
            Err(e) => Err(format!("{errors}; LockScreen.SetImageFileAsync: {e}")),
        }
    }

    /// Best-effort copy of the current lock image to `dest` (previous.jpg).
    /// Only works when OriginalImageFile is a readable file:// URI.
    pub fn save_current_as(dest: &Path) -> Result<PathBuf, String> {
        let uri = original_uri()?;
        let path = file_uri_to_path(&uri)
            .ok_or_else(|| format!("current lock image is not a plain file ({uri})"))?;
        std::fs::copy(&path, dest).map_err(|e| format!("copy {}: {e}", path.display()))?;
        Ok(path)
    }

    fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
        let rest = uri.strip_prefix("file:///").or_else(|| uri.strip_prefix("file://"))?;
        let mut out = String::new();
        let bytes = rest.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                if let Ok(n) = u8::from_str_radix(&rest[i + 1..i + 3], 16) {
                    out.push(n as char);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i] as char);
            i += 1;
        }
        Some(PathBuf::from(out.replace('/', "\\")))
    }
}

#[cfg(not(windows))]
mod winrt {
    use std::path::{Path, PathBuf};
    pub fn is_supported() -> Result<bool, String> {
        Err("not Windows".into())
    }
    pub fn original_uri() -> Result<String, String> {
        Err("not Windows".into())
    }
    pub fn set_lock_image(_path: &Path) -> Result<&'static str, String> {
        Err("not Windows".into())
    }
    pub fn save_current_as(_dest: &Path) -> Result<PathBuf, String> {
        Err("not Windows".into())
    }
}


// ------------------------------------------------- sign-in background fix
//
// Sign-in (PIN/password) reuses the lock picture only when
// "Show the lock screen background picture on the sign-in screen" is on.
// Backing values (both HKLM, so writing may need one UAC elevation):
//   HKLM\...\SystemProtectedUserData\<SID>\AnyoneRead\LockScreen
//       HideLogonBackgroundImage  0 = show (default), 1 = hide
//   HKLM\SOFTWARE\Policies\Microsoft\Windows\System
//       DisableLogonBackgroundImage  1 = machine policy blocks it
// We set Hide=0 and delete a blocking policy value (deleting restores
// the Windows default and re-enables the Settings toggle; setting the
// policy to 0 would keep the toggle greyed). Previous values are saved
// to %APPDATA%\HKLoginScreen\signin-backup.txt before first change.

const POLICY_KEY: &str = r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System";

fn run_cmd(program: &str, args: &[&str]) -> Result<(bool, String), String> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok((out.status.success(), text))
}

/// Current user's SID string, e.g. S-1-5-21-...-1001 (via whoami).
fn current_sid() -> Result<String, String> {
    let (ok, text) = run_cmd("whoami.exe", &["/user", "/fo", "csv", "/nh"])?;
    if !ok {
        return Err(format!("whoami failed: {}", text.trim()));
    }
    for token in text.split(|c: char| c == '"' || c == ',' || c.is_whitespace()) {
        if token.starts_with("S-1-") {
            return Ok(token.to_string());
        }
    }
    Err(format!("could not parse SID from whoami: {}", text.trim()))
}

fn lockscreen_key(sid: &str) -> String {
    format!(
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\SystemProtectedUserData\{sid}\AnyoneRead\LockScreen"
    )
}

/// Read a REG_DWORD; Ok(None) = value absent, Err = query failed.
fn reg_read_dword(key: &str, name: &str) -> Result<Option<u32>, String> {
    let (ok, text) = run_cmd("reg.exe", &["query", key, "/v", name])?;
    if !ok {
        if text.contains("unable to find") || text.contains("ERROR: The system was unable") {
            return Ok(None);
        }
        return Err(format!("reg query {key} {name}: {}", text.trim()));
    }
    for line in text.lines() {
        if line.contains(name) {
            if let Some(hex) = line.split_whitespace().last() {
                let v = u32::from_str_radix(hex.trim_start_matches("0x"), 16)
                    .map_err(|e| format!("bad DWORD {hex}: {e}"))?;
                return Ok(Some(v));
            }
        }
    }
    Ok(None)
}

fn reg_write_dword(key: &str, name: &str, value: u32) -> Result<(), String> {
    let v = value.to_string();
    let (ok, text) = run_cmd(
        "reg.exe",
        &["add", key, "/v", name, "/t", "REG_DWORD", "/d", &v, "/f"],
    )?;
    if ok {
        Ok(())
    } else {
        Err(text.trim().to_string())
    }
}

fn reg_delete_value(key: &str, name: &str) -> Result<(), String> {
    let (ok, text) = run_cmd("reg.exe", &["delete", key, "/v", name, "/f"])?;
    if ok {
        Ok(())
    } else {
        Err(text.trim().to_string())
    }
}

struct SignInState {
    sid: String,
    hide: Option<u32>,
    policy: Option<u32>,
    acrylic: Option<u32>, // DisableAcrylicBackgroundOnLogon, 1 = clear
}

fn signin_state() -> Result<SignInState, String> {
    let sid = current_sid()?;
    let hide = reg_read_dword(&lockscreen_key(&sid), "HideLogonBackgroundImage")?;
    let policy = reg_read_dword(POLICY_KEY, "DisableLogonBackgroundImage")?;
    let acrylic = reg_read_dword(POLICY_KEY, "DisableAcrylicBackgroundOnLogon")?;
    Ok(SignInState { sid, hide, policy, acrylic })
}

fn signin_already_on(st: &SignInState) -> bool {
    st.hide.unwrap_or(0) == 0 && st.policy.unwrap_or(0) == 0
}

fn signin_matches(st: &SignInState, show: bool) -> bool {
    if show { signin_already_on(st) } else { st.hide.unwrap_or(0) != 0 || st.policy.unwrap_or(0) != 0 }
}

fn acrylic_matches(st: &SignInState, clear: bool) -> bool {
    if clear { st.acrylic.unwrap_or(0) != 0 } else { st.acrylic.unwrap_or(0) == 0 }
}

fn backup_signin_values(st: &SignInState) {
    let path = app_dir().join("signin-backup.txt");
    if path.exists() {
        return; // keep the original pre-HK values
    }
    let _ = std::fs::create_dir_all(app_dir());
    let fmt = |v: Option<u32>| v.map(|n| n.to_string()).unwrap_or_else(|| "absent".into());
    let _ = std::fs::write(
        path,
        format!(
            "sid={}\nHideLogonBackgroundImage={}\nDisableLogonBackgroundImage={}\nDisableAcrylicBackgroundOnLogon={}\n",
            st.sid,
            fmt(st.hide),
            fmt(st.policy),
            fmt(st.acrylic)
        ),
    );
}

/// Direct registry fix. Succeeds unelevated only if the key ACLs allow
/// it; otherwise returns Err and the caller elevates once.
fn set_signin_direct(show: bool, clear: Option<bool>) -> Result<String, String> {
    let st = signin_state()?;
    let acrylic_ok = clear.map(|c| acrylic_matches(&st, c)).unwrap_or(true);
    if signin_matches(&st, show) && acrylic_ok {
        return Ok(match (show, clear) {
            (true, Some(true)) => "sign-in background already on, clear (no Windows blur)".into(),
            (true, Some(false)) => "sign-in background already on, Windows blur restored".into(),
            (true, None) => "sign-in background already on".into(),
            (false, _) => "sign-in background already off".into(),
        });
    }
    backup_signin_values(&st);
    // Hide=0 show lock picture on sign-in; Hide=1 plain sign-in.
    reg_write_dword(&lockscreen_key(&st.sid), "HideLogonBackgroundImage", if show {0} else {1})
        .map_err(|e| format!("HideLogonBackgroundImage: {e}"))?;
    if show && st.policy.unwrap_or(0) != 0 {
        reg_delete_value(POLICY_KEY, "DisableLogonBackgroundImage")
            .map_err(|e| format!("DisableLogonBackgroundImage policy: {e}"))?;
    }
    // Windows acrylic blur on sign-in is separate from the app Blur
    // slider: DisableAcrylicBackgroundOnLogon=1 = clear sign-in,
    // deleting the value restores the Windows default blur.
    if let Some(clear) = clear {
        if clear {
            reg_write_dword(POLICY_KEY, "DisableAcrylicBackgroundOnLogon", 1)
                .map_err(|e| format!("DisableAcrylicBackgroundOnLogon: {e}"))?;
        } else if st.acrylic.is_some() {
            reg_delete_value(POLICY_KEY, "DisableAcrylicBackgroundOnLogon")
                .map_err(|e| format!("DisableAcrylicBackgroundOnLogon: {e}"))?;
        }
    }
    let after = signin_state()?;
    let acrylic_ok = clear.map(|c| acrylic_matches(&after, c)).unwrap_or(true);
    if signin_matches(&after, show) && acrylic_ok {
        Ok(match (show, clear) {
            (true, Some(true)) => "sign-in background turned on, clear (DisableAcrylicBackgroundOnLogon=1)".into(),
            (true, Some(false)) => "sign-in background turned on, Windows blur restored".into(),
            (true, None) => "sign-in background turned on".into(),
            (false, _) => "sign-in background turned off".into(),
        })
    } else {
        Err(format!("registry still shows Hide={:?} Policy={:?} DisableAcrylic={:?}", after.hide, after.policy, after.acrylic))
    }
}

fn enable_signin_direct() -> Result<String, String> { set_signin_direct(true, Some(true)) }

/// Re-launch self elevated (--enable-signin-bg) and wait. One UAC prompt;
/// the elevated copy writes its result to signin-fix-result.txt.
fn set_signin_elevated(show: bool, clear: Option<bool>) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let result_path = app_dir().join("signin-fix-result.txt");
    let _ = std::fs::remove_file(&result_path);
    let exe_q = exe.display().to_string().replace('\'', "''");
    let show_arg = if show { "1" } else { "0" };
    let clear_arg = match clear { Some(true) => "1", Some(false) => "0", None => "keep" };
    let script = format!(
        "$p = Start-Process -FilePath '{exe_q}' -ArgumentList '--set-signin-bg','{show_arg}','{clear_arg}' \
         -Verb RunAs -PassThru -Wait; exit $p.ExitCode"
    );
    let (ok, text) = run_cmd(
        "powershell.exe",
        &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script],
    )?;
    let detail = std::fs::read_to_string(&result_path).unwrap_or_default();
    if ok {
        Ok(format!(
            "sign-in background updated (admin approved once){}",
            if detail.trim().is_empty() {
                String::new()
            } else {
                format!(": {}", detail.trim())
            }
        ))
    } else if detail.trim().is_empty() {
        Err(format!(
            "admin approval was declined or elevation failed ({})",
            text.trim()
        ))
    } else {
        Err(detail.trim().to_string())
    }
}

/// Full sign-in fix: direct first, one UAC elevation only if denied.
fn set_signin_background(show: bool, clear: Option<bool>) -> Result<String, String> {
    match set_signin_direct(show, clear) {
        Ok(m) => Ok(m),
        Err(direct_err) => set_signin_elevated(show, clear)
            .map_err(|e| format!("{e} [direct attempt: {direct_err}]")),
    }
}

fn signin_report() -> String {
    match signin_state() {
        Ok(st) => format!(
            "Sign-in background: {} (HideLogonBackgroundImage={:?}, \
             DisableLogonBackgroundImage policy={:?}, \
             DisableAcrylicBackgroundOnLogon={:?} [{}], SID={})",
            if signin_already_on(&st) { "ON — sign-in reuses lock picture" } else { "OFF — sign-in will NOT show the photo until fixed" },
            st.hide,
            st.policy,
            st.acrylic,
            if st.acrylic.unwrap_or(0) != 0 { "clear, no Windows blur" } else { "Windows acrylic blur" },
            st.sid
        ),
        Err(e) => format!("Sign-in background: unknown ({e})"),
    }
}

// ---------------------------------------------------------------- actions

fn previous_path() -> PathBuf {
    app_dir().join("previous.jpg")
}

/// Save the pre-HK lock image once (until a restore clears it), so
/// "Restore previous" returns to what was there before this app.
fn remember_previous() -> String {
    let prev = previous_path();
    if prev.exists() {
        return "previous lock image already saved".into();
    }
    let _ = std::fs::create_dir_all(app_dir());
    match winrt::save_current_as(&prev) {
        Ok(src) => format!("saved previous lock image from {}", src.display()),
        Err(e) => format!("could not save previous lock image ({e}); Windows default restore still works"),
    }
}

fn unique_staged_name(tag: &str) -> PathBuf {
    // Microsoft: re-setting with the same file name as last time fails,
    // so every apply uses a fresh unique name.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    app_dir().join(format!("{tag}-{nanos}.jpg"))
}

fn stage_photo(photo: &Path, options: &Options, tag: &str) -> Result<PathBuf, String> {
    let src = image::open(photo).map_err(|e| format!("cannot open photo: {e}"))?;
    let img = render(&src, RENDER_W, RENDER_H, options);
    let _ = std::fs::create_dir_all(app_dir());
    let staged = unique_staged_name(tag);
    save_jpeg(&img, &staged)?;
    Ok(staged)
}

/// Set lock screen: photo on lock AND sign-in reuse ON, so the same
/// photo shows clear on lock (Win+L / restart) and, with Clear
/// sign-in on (default), clear behind sign-in too — no Windows blur.
/// (v5 turned reuse OFF, which left the sign-in screen empty/plain
/// after restart — fixed in v6/1.0.5.)
fn apply_lock(photo: &Path, options: &Options) -> Result<String, String> {
    let note = remember_previous();
    let staged = stage_photo(photo, options, "lock")?;
    let route = winrt::set_lock_image(&staged)?;
    // Verify Windows actually took the staged image (cache/original URI).
    let verify = match winrt::original_uri() {
        Ok(uri) => format!("current lock image: {uri}"),
        Err(e) => format!("could not read back lock image ({e})"),
    };
    let signin = match set_signin_background(true, Some(options.clear_signin)) {
        Ok(m) => m,
        Err(e) => format!("WARNING sign-in background could not be turned on ({e}) — lock photo is set, sign-in may stay plain; approve the admin prompt or enable Settings > Personalization > Lock screen > Show lock screen background on sign-in"),
    };
    Ok(format!("Lock + sign-in photo set via {route}; {signin}; {verify}. Win+L to check, then click/key for sign-in — both should be clear (if sign-in still blurs, restart once). ({note})"))
}

/// Set login (sign-in) screen: Windows has ONE shared lock/sign-in
/// picture, so this sets the photo + turns sign-in reuse ON. The lock
/// screen shows the same photo — no Windows API allows a different
/// sign-in-only picture (see docs/RESEARCH.md).
fn apply_login(photo: &Path, options: &Options) -> Result<String, String> {
    let note = remember_previous();
    let staged = stage_photo(photo, options, "login")?;
    let route = winrt::set_lock_image(&staged)?;
    let signin = match set_signin_background(true, Some(options.clear_signin)) {
        Ok(m) => m,
        Err(e) => format!("WARNING sign-in background could not be turned on ({e})"),
    };
    Ok(format!("Login screen set via {route}; {signin}. Win+L, then click/key: photo clear behind PIN/password (Windows shares one picture, so lock shows it too). ({note})"))
}

fn restore_previous() -> Result<String, String> {
    let prev = previous_path();
    if !prev.exists() {
        return Err(
            "No previous lock image saved yet — it is saved the first time you Apply.".into(),
        );
    }
    // Copy to a fresh unique name (same-name re-set fails).
    let staged = unique_staged_name("restore");
    std::fs::copy(&prev, &staged).map_err(|e| e.to_string())?;
    let route = winrt::set_lock_image(&staged)?;
    let _ = std::fs::remove_file(&prev);
    Ok(format!("Previous lock screen restored via {route}. Press Win+L to see it."))
}

fn windows_default_image() -> Option<PathBuf> {
    let windir = std::env::var_os("WINDIR").map(PathBuf::from)?;
    for name in ["img100.jpg", "img101.jpg", "img102.jpg", "img103.jpg", "img104.jpg"] {
        let p = windir.join("Web").join("Screen").join(name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn restore_default() -> Result<String, String> {
    let def = windows_default_image()
        .ok_or("Windows default lock image (C:\\Windows\\Web\\Screen\\img100.jpg) not found")?;
    let _ = std::fs::create_dir_all(app_dir());
    let staged = unique_staged_name("default");
    std::fs::copy(&def, &staged).map_err(|e| e.to_string())?;
    let route = winrt::set_lock_image(&staged)?;
    let _ = std::fs::remove_file(previous_path());
    let signin = set_signin_background(true, Some(false)).unwrap_or_else(|e| format!("sign-in switch unchanged ({e})"));
    Ok(format!(
        "Reset to Windows default ({}) via {route}; {signin}. Press Win+L to see it.",
        def.display()
    ))
}

fn check_report() -> String {
    let mut s = format!("HK Login Screen {VERSION} — check (changes nothing)\n");
    s.push_str(&format!("IsSupported: {:?}\n", winrt::is_supported()));
    s.push_str(&format!("OriginalImageFile: {:?}\n", winrt::original_uri()));
    s.push_str(&format!("Windows default image: {:?}\n", windows_default_image()));
    s.push_str(&format!("App data folder: {}\n", app_dir().display()));
    s.push_str(&format!("Saved previous: {}\n", previous_path().exists()));
    s.push_str(&format!("{}\n", signin_report()));
    s
}

// ---------------------------------------------------------------- GUI

enum JobResult {
    Done(String),
    Failed(String),
}

struct Gui {
    state: State,
    photo: Option<PathBuf>,
    src: Option<DynamicImage>,
    preview: Option<egui::TextureHandle>,
    preview_dirty: bool,
    logo: Option<egui::TextureHandle>,
    status: String,
    status_ok: bool,
    busy: bool,
    pick_rx: Option<Receiver<Option<PathBuf>>>,
    job_rx: Option<Receiver<JobResult>>,
}

impl Gui {
    fn new() -> Gui {
        let state = State::load();
        let photo = state.last.clone().filter(|p| p.exists());
        let src = photo.as_deref().and_then(|p| image::open(p).ok());
        Gui {
            state,
            photo,
            src,
            preview: None,
            preview_dirty: true,
            logo: None,
            status: "Select a photo, then Set lock screen (shows on lock + sign-in). Win+L to check."
                .into(),
            status_ok: true,
            busy: false,
            pick_rx: None,
            job_rx: None,
        }
    }

    fn set_photo(&mut self, path: PathBuf) {
        match image::open(&path) {
            Ok(img) => {
                self.src = Some(img);
                self.photo = Some(path.clone());
                self.state.last = Some(path.clone());
                self.state.recent.retain(|p| p != &path);
                self.state.recent.insert(0, path);
                self.state.recent.truncate(8);
                self.state.save();
                self.preview_dirty = true;
                self.status = "Photo loaded — click Set lock screen.".into();
                self.status_ok = true;
            }
            Err(e) => {
                self.status = format!("Cannot open that photo: {e}");
                self.status_ok = false;
            }
        }
    }

    fn start_job<F>(&mut self, ctx: &egui::Context, f: F)
    where
        F: FnOnce() -> Result<String, String> + Send + 'static,
    {
        let (tx, rx): (Sender<JobResult>, Receiver<JobResult>) = channel();
        self.job_rx = Some(rx);
        self.busy = true;
        self.status = "Working…".into();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = match f() {
                Ok(m) => JobResult::Done(m),
                Err(e) => JobResult::Failed(e),
            };
            let _ = tx.send(r);
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        if let Some(rx) = &self.pick_rx {
            if let Ok(picked) = rx.try_recv() {
                self.pick_rx = None;
                if let Some(p) = picked {
                    self.set_photo(p);
                }
            }
        }
        if let Some(rx) = &self.job_rx {
            if let Ok(result) = rx.try_recv() {
                self.job_rx = None;
                self.busy = false;
                match result {
                    JobResult::Done(m) => {
                        self.status = m;
                        self.status_ok = true;
                    }
                    JobResult::Failed(e) => {
                        self.status = format!("Failed: {e}");
                        self.status_ok = false;
                    }
                }
            }
        }
    }

    fn refresh_preview(&mut self, ctx: &egui::Context) {
        if !self.preview_dirty {
            return;
        }
        self.preview_dirty = false;
        if let Some(src) = &self.src {
            let img = render(src, 800, 450, &self.state.options);
            let (w, h) = (img.width() as usize, img.height() as usize);
            let mut rgba = Vec::with_capacity(w * h * 4);
            for p in img.pixels() {
                rgba.extend_from_slice(&[p.0[0], p.0[1], p.0[2], 255]);
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
            self.preview = Some(ctx.load_texture("preview", color, egui::TextureOptions::LINEAR));
        } else {
            self.preview = None;
        }
    }
}

/// Rectangular curved button (HK house rule: ~12px radius, no pills).
fn hk_button(ui: &mut Ui, rect: Rect, label: &str, primary: bool, enabled: bool) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(label), Sense::click());
    let p = ui.painter();
    let fill = if !enabled {
        CARD
    } else if primary {
        if resp.hovered() { ORANGE_HI } else { ORANGE }
    } else if resp.hovered() {
        Color32::from_rgb(0x2c, 0x33, 0x3d)
    } else {
        CARD
    };
    p.rect_filled(rect, CornerRadius::same(12), fill);
    if !primary {
        p.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, EDGE), egui::StrokeKind::Inside);
    }
    let color = if !enabled {
        MUTED
    } else if primary {
        DARK_ON_ACCENT
    } else {
        TEXT
    };
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.5),
        color,
    );
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, suffix: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(MUTED).size(13.0));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{:.0}{suffix}", *value)).color(TEXT).size(13.0));
        });
    });
    let resp = ui.add(egui::Slider::new(value, range).show_value(false));
    if resp.changed() {
        changed = true;
    }
    changed
}

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll();
        self.refresh_preview(&ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(300));

        // Background
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0, INK);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(egui::Margin::same(18)))
            .show(ui, |ui| {
                // Header: transparent H logo + title
                ui.horizontal(|ui| {
                    if self.logo.is_none() {
                        let img = egui::ColorImage::from_rgba_unmultiplied(
                            [128, 128],
                            include_bytes!("../assets/hk-logo-128.rgba"),
                        );
                        self.logo = Some(ctx.load_texture("hk-logo", img, egui::TextureOptions::LINEAR));
                    }
                    if let Some(logo) = &self.logo {
                        let resp = ui.add(
                            egui::Image::new((logo.id(), vec2(44.0, 44.0))).sense(Sense::click()),
                        );
                        if resp.clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab("https://heshamkholef.com"));
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("HK Login Screen").color(TEXT).size(22.0).strong(),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Your Windows lock screen photo  ·  v{VERSION}"
                            ))
                            .color(MUTED)
                            .size(12.5),
                        );
                    });
                });
                ui.add_space(12.0);

                ui.horizontal_top(|ui| {
                    // Left: preview + photo row
                    ui.vertical(|ui| {
                        ui.set_width(620.0);
                        let (rect, _) = ui.allocate_exact_size(vec2(620.0, 349.0), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(rect, CornerRadius::same(14), PANEL);
                        if let Some(tex) = &self.preview {
                            p.image(
                                tex.id(),
                                rect,
                                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            // Mock lock-screen clock so framing reads true.
                            p.text(
                                pos2(rect.left() + 28.0, rect.bottom() - 78.0),
                                egui::Align2::LEFT_BOTTOM,
                                "9:41",
                                FontId::proportional(52.0),
                                Color32::WHITE,
                            );
                            p.text(
                                pos2(rect.left() + 30.0, rect.bottom() - 34.0),
                                egui::Align2::LEFT_BOTTOM,
                                "Sunday, December 27",
                                FontId::proportional(16.0),
                                Color32::from_white_alpha(220),
                            );
                        } else {
                            p.text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "Choose a photo to begin",
                                FontId::proportional(17.0),
                                MUTED,
                            );
                        }
                        p.rect_stroke(
                            rect,
                            CornerRadius::same(14),
                            Stroke::new(1.0, EDGE),
                            egui::StrokeKind::Inside,
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(
                                self.photo
                                    .as_deref()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_else(|| "No photo chosen yet".into()),
                            )
                            .color(MUTED)
                            .size(12.0),
                        );
                        ui.add_space(6.0);
                        let (row, _) = ui.allocate_exact_size(vec2(620.0, 42.0), Sense::hover());
                        let pick = Rect::from_min_size(row.min, vec2(620.0, 42.0));
                        if hk_button(ui, pick, "Select photo…", true, !self.busy)
                            && self.pick_rx.is_none()
                        {
                            let (tx, rx) = channel();
                            self.pick_rx = Some(rx);
                            std::thread::spawn(move || {
                                let picked = rfd::FileDialog::new()
                                    .set_title("Select a photo")
                                    .add_filter("Photos", &["jpg", "jpeg", "png", "webp", "bmp", "gif"])
                                    .pick_file();
                                let _ = tx.send(picked);
                            });
                        }
                    });

                    ui.add_space(14.0);

                    // Right: options
                    ui.vertical(|ui| {
                        ui.set_width(300.0);
                        ui.label(RichText::new("Options").color(TEXT).size(15.0).strong());
                        ui.add_space(4.0);
                        // Fit segmented control
                        let (row, _) = ui.allocate_exact_size(vec2(300.0, 38.0), Sense::hover());
                        for (i, (fit, label)) in
                            [(Fit::Fill, "Fill"), (Fit::Fit, "Fit"), (Fit::Center, "Center")]
                                .iter()
                                .enumerate()
                        {
                            let r = Rect::from_min_size(
                                pos2(row.left() + i as f32 * 102.0, row.top()),
                                vec2(96.0, 38.0),
                            );
                            let active = self.state.options.fit == *fit;
                            if hk_button(ui, r, label, active, true) && !active {
                                self.state.options.fit = *fit;
                                self.state.save();
                                self.preview_dirty = true;
                            }
                        }
                        ui.add_space(8.0);
                        let o = &mut self.state.options;
                        let mut changed = false;
                        changed |= slider(ui, "Darken (clock readability)", &mut o.darken, 0.0..=80.0, "%");
                        changed |= slider(ui, "Blur", &mut o.blur, 0.0..=40.0, "");
                        changed |= slider(ui, "Zoom", &mut o.zoom, 100.0..=250.0, "%");
                        changed |= slider(ui, "Position X", &mut o.posx, 0.0..=100.0, "%");
                        changed |= slider(ui, "Position Y", &mut o.posy, 0.0..=100.0, "%");
                        if changed {
                            self.state.save();
                            self.preview_dirty = true;
                        }
                        ui.add_space(6.0);
                        if ui
                            .checkbox(
                                &mut self.state.options.clear_signin,
                                RichText::new("Clear sign-in (no Windows blur)")
                                    .color(TEXT)
                                    .size(13.0),
                            )
                            .on_hover_text(
                                "Windows adds its own acrylic blur behind the PIN/password prompt, even when Blur above is 0. On (default): sign-in shows the photo clear like the lock screen. Off: restore the Windows blur. Applies when you click Set lock screen; Reset default restores the blur.",
                            )
                            .changed()
                        {
                            self.state.save();
                        }
                        ui.add_space(10.0);
                        let can_apply = self.photo.is_some() && !self.busy;
                        let (r, _) = ui.allocate_exact_size(vec2(300.0, 46.0), Sense::hover());
                        if hk_button(ui, r, "Set lock screen", true, can_apply) {
                            if let Some(photo) = self.photo.clone() {
                                let options = self.state.options.clone();
                                self.start_job(&ctx, move || apply_lock(&photo, &options));
                            }
                        }
                        ui.add_space(10.0);
                        let (r, _) = ui.allocate_exact_size(vec2(300.0, 40.0), Sense::hover());
                        if hk_button(ui, r, "Reset default", false, !self.busy) {
                            self.start_job(&ctx, restore_default);
                        }
                    });
                });

                ui.add_space(12.0);
                // Status card
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, CornerRadius::same(12), PANEL);
                p.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, EDGE), egui::StrokeKind::Inside);
                p.circle_filled(
                    pos2(rect.left() + 20.0, rect.center().y),
                    5.0,
                    if self.busy { ORANGE } else if self.status_ok { GREEN } else { Color32::from_rgb(0xe0, 0x4c, 0x4c) },
                );
                let job = egui::text::LayoutJob::simple(
                    self.status.clone(),
                    FontId::proportional(13.0),
                    TEXT,
                    rect.width() - 52.0,
                );
                let galley = p.layout_job(job);
                p.galley(
                    pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0),
                    galley,
                    TEXT,
                );
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(FOOTER).color(MUTED).size(12.0));
                });
            });
    }
}

fn apply_style(ctx: &egui::Context) {
    if let Some(windows_dir) = std::env::var_os("WINDIR") {
        if let Ok(font) = std::fs::read(PathBuf::from(windows_dir).join("Fonts/segoeui.ttf")) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "Segoe UI".into(),
                std::sync::Arc::new(egui::FontData::from_owned(font)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "Segoe UI".into());
            ctx.set_fonts(fonts);
        }
    }
    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = Color32::TRANSPARENT;
    style.visuals.window_fill = INK;
    style.visuals.extreme_bg_color = PANEL;
    style.visuals.selection.bg_fill = ORANGE;
    style.visuals.widgets.inactive.bg_fill = CARD;
    style.visuals.widgets.inactive.weak_bg_fill = CARD;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, EDGE);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2c, 0x33, 0x3d);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(0x35, 0x3d, 0x49);
    for w in [
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(12);
    }
    style.spacing.item_spacing = vec2(8.0, 8.0);
    ctx.set_global_style(style);
}

fn run_gui() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HK Login Screen — HotShells")
            .with_inner_size([1080.0, 780.0])
            .with_min_inner_size([1080.0, 780.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/hk-logo-128.rgba").to_vec(),
                width: 128,
                height: 128,
            }),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "HK Login Screen",
        options,
        Box::new(|cc| {
            apply_style(&cc.egui_ctx);
            Ok(Box::new(Gui::new()))
        }),
    )
    .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- main

#[cfg(windows)]
fn alloc_console() {
    unsafe {
        let _ = windows::Win32::System::Console::AllocConsole();
    }
}
#[cfg(not(windows))]
fn alloc_console() {}

const HELP: &str = "\
HK Login Screen for Windows 1.2.0

Usage: HKLoginScreen.exe [--check | --set-lock <photo> | --set-login <photo> | --reset-default]

  (no args)           Open the app
  --check             Report WinRT + lock image + sign-in switch (changes nothing)
  --set-lock <photo>  Photo on lock + sign-in (reuse on)
  --set-login <photo> Photo behind sign-in prompt (reuse on; lock shares it)
  --reset-default     Windows default picture, sign-in reuse on

Lock vs sign-in: sign-in reuses the lock picture only when \"Show the
lock screen background picture on the sign-in screen\" is on. Apply
turns it on (HideLogonBackgroundImage=0; a blocking
DisableLogonBackgroundImage policy is removed, previous values backed
up to %APPDATA%\\HKLoginScreen\\signin-backup.txt). Those are HKLM
values, so Windows may ask for admin approval (UAC) once. A different
sign-in-only picture is not supported by any Windows API. Windows
also adds its own acrylic blur on sign-in (even with app Blur = 0);
Clear sign-in (default on) sets DisableAcrylicBackgroundOnLogon=1 so
sign-in is clear like the lock. Reset default deletes that value and
restores the Windows blur.

Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result: Result<Option<String>, String> = match args.as_slice() {
        [] => run_gui().map(|_| None),
        [a] if a == "--help" || a == "-h" => {
            alloc_console();
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        [a] if a == "--check" => {
            alloc_console();
            Ok(Some(check_report()))
        }
        [a, photo] if a == "--set" || a == "--set-login" => {
            alloc_console();
            apply_login(Path::new(photo), &Options::default()).map(Some)
        }
        [a, photo] if a == "--set-lock" => {
            alloc_console();
            apply_lock(Path::new(photo), &Options::default()).map(Some)
        }
        [a, v] if a == "--set-signin-bg" => {
            alloc_console();
            let show = v == "1";
            let r = set_signin_direct(show, None);
            let _ = std::fs::create_dir_all(app_dir());
            let _ = std::fs::write(app_dir().join("signin-fix-result.txt"),
                match &r { Ok(m) => m.clone(), Err(e) => e.clone() });
            r.map(Some)
        }
        [a, v, c] if a == "--set-signin-bg" => {
            alloc_console();
            let show = v == "1";
            let clear = match c.as_str() { "1" => Some(true), "0" => Some(false), _ => None };
            let r = set_signin_direct(show, clear);
            let _ = std::fs::create_dir_all(app_dir());
            let _ = std::fs::write(app_dir().join("signin-fix-result.txt"),
                match &r { Ok(m) => m.clone(), Err(e) => e.clone() });
            r.map(Some)
        }
        [a] if a == "--enable-signin-bg" => {
            alloc_console();
            let r = enable_signin_direct();
            let _ = std::fs::create_dir_all(app_dir());
            let _ = std::fs::write(
                app_dir().join("signin-fix-result.txt"),
                match &r {
                    Ok(m) => m.clone(),
                    Err(e) => e.clone(),
                },
            );
            r.map(Some)
        }
        [a] if a == "--restore-previous" => {
            alloc_console();
            restore_previous().map(Some)
        }
        [a] if a == "--restore-default" || a == "--reset-default" => {
            alloc_console();
            restore_default().map(Some)
        }
        _ => {
            alloc_console();
            eprintln!("unknown argument(s): {}\n\n{HELP}", args.join(" "));
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(Some(msg)) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("HKLoginScreen: {e}");
            ExitCode::FAILURE
        }
    }
}
