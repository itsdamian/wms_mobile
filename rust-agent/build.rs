// Build script for Rust agent
// Handles Android-specific build configuration

fn main() {
    // Set Android-specific linker flags if building for Android
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "android" {
        println!("cargo:rustc-link-lib=log");
        println!("cargo:rustc-link-lib=android");
    }
}
