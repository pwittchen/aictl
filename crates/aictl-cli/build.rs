use std::process::Command;

fn main() {
    add_swift_rpath();

    let datetime = Command::new("date")
        .arg("-u")
        .arg("+%Y-%m-%d %H:%M:%S UTC")
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                String::from_utf8(o.stdout).ok()
            } else {
                None
            }
        })
        .map_or_else(|| "unknown".to_string(), |s| s.trim().to_string());
    println!("cargo:rustc-env=AICTL_BUILD_DATETIME={datetime}");
    println!("cargo:rerun-if-changed=NONEXISTENT_FILE_TO_FORCE_RERUN");
}

/// The engine's `apple-intelligence` feature links the Swift runtime, which the
/// linker records as `@rpath/...` because Rust targets macOS 11. The libraries
/// ship with the OS, so point the rpath there. Link arguments do not propagate
/// from a library's build script, hence the copy in every binary crate.
fn add_swift_rpath() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if os == "macos" && arch == "aarch64" {
        println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
    }
}
