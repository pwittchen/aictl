//! Compiles the Swift shim behind the `apple-intelligence` feature.
//!
//! Apple's `FoundationModels` framework is Swift-only, so the engine reaches
//! it through a small static library with a C ABI. On every other target, and
//! whenever the feature is off, this script does nothing.

use std::path::PathBuf;
use std::process::Command;

const SHIM: &str = "src/llm/apple/shim.swift";

/// Deployment target of the shim. The framework itself needs macOS 26, but
/// every use is behind `#available`, so the linker references it weakly and
/// the binary still starts on older systems.
const SWIFT_TARGET: &str = "arm64-apple-macosx13.0";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={SHIM}");
    println!("cargo:rerun-if-env-changed=DEVELOPER_DIR");
    println!("cargo:rerun-if-env-changed=SDKROOT");

    let enabled = std::env::var_os("CARGO_FEATURE_APPLE_INTELLIGENCE").is_some();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if !enabled || os != "macos" || arch != "aarch64" {
        return;
    }

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let sdk = Command::new("xcrun")
        .args(["--sdk", "macosx", "--show-sdk-path"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| PathBuf::from(s.trim()))
        .expect("the `apple-intelligence` feature needs Xcode or the Command Line Tools");
    assert!(
        sdk.join("System/Library/Frameworks/FoundationModels.framework")
            .exists(),
        "the `apple-intelligence` feature needs the macOS 26 SDK or newer (Xcode 26+), found {}",
        sdk.display()
    );

    let status = Command::new("xcrun")
        .args(["--sdk", "macosx", "swiftc"])
        .args(["-emit-library", "-static", "-parse-as-library", "-O"])
        .args(["-swift-version", "5"])
        .args(["-module-name", "AictlApple", "-target", SWIFT_TARGET])
        .arg("-sdk")
        .arg(&sdk)
        .arg("-o")
        .arg(out_dir.join("libaictl_apple.a"))
        .arg(SHIM)
        .status()
        .expect("failed to run swiftc");
    assert!(status.success(), "swiftc failed to compile {SHIM}");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=aictl_apple");
    // For this crate's own tests; the binary crates add the same rpath.
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
    // The object file names the Swift runtime libraries it needs; the linker
    // only has to know where their stubs live.
    println!(
        "cargo:rustc-link-search=native={}",
        sdk.join("usr/lib/swift").display()
    );
}
