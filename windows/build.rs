//! Embed the transparent H icon + version info into the Windows exe
//! using `zig rc` when available (cross-compile from Linux). Skips
//! gracefully elsewhere — shortcuts still carry the .ico.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/HKLoginScreen.ico");
    println!("cargo:rerun-if-changed=packaging/windows/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let res = out.join("app.res");
    let zig_candidates = [
        std::env::var("ZIG").unwrap_or_default(),
        "/home/hatch/workspace/tools/zig/zig-x86_64-linux-0.15.2/zig".into(),
        "zig".into(),
    ];
    for zig in zig_candidates.iter().filter(|z| !z.is_empty()) {
        let ok = Command::new(zig)
            .args(["rc", "/fo"])
            .arg(&res)
            .arg(root.join("packaging/windows/app.rc"))
            .current_dir(&root)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok && res.exists() {
            println!("cargo:rustc-link-arg={}", res.display());
            return;
        }
    }
    println!("cargo:warning=zig rc not available; exe icon/version not embedded");
}
