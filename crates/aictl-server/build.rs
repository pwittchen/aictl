fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    add_swift_rpath();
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
