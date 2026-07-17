# Rust Agent Build Guide

This document describes how to build the Rust agent for Android.

## Prerequisites

### 1. Install Rust

Download and install Rust from [rustup.rs](https://rustup.rs/)

```bash
# Verify installation
rustc --version
cargo --version
```

### 2. Install Android NDK

#### Option A: Via Android Studio
1. Open Android Studio
2. Go to Tools → SDK Manager
3. Select "SDK Tools" tab
4. Check "NDK (Side by side)"
5. Click "Apply" to install

#### Option B: Via Command Line
Download from [Android NDK Downloads](https://developer.android.com/ndk/downloads)

### 3. Set Environment Variables

#### Windows (PowerShell)
```powershell
$env:ANDROID_NDK_HOME = "C:\Users\YourName\AppData\Local\Android\Sdk\ndk\26.1.10909125"
# Or add to system environment variables permanently
```

#### Linux/macOS
```bash
export ANDROID_NDK_HOME=/path/to/android-ndk
# Add to ~/.bashrc or ~/.zshrc for persistence
```

### 4. Install Rust Android Targets

```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
```

## Building

### Verify Build Environment

Before building, verify your environment is set up correctly:

```powershell
# Windows
.\verify-build-env.ps1

# Linux/macOS
./verify-build-env.sh
```

### Build for Android

#### Windows
```powershell
.\build-android.ps1
```

#### Linux/macOS
```bash
chmod +x build-android.sh
./build-android.sh
```

### Build Output

The build script will generate `.so` files for each target architecture:

```
target/
├── aarch64-linux-android/
│   └── release/
│       └── librust_agent.so
└── armv7-linux-androideabi/
    └── release/
        └── librust_agent.so
```

## Manual Build

If you prefer to build manually:

```bash
# Build for ARM64 (most modern devices)
cargo build --target aarch64-linux-android --release

# Build for ARMv7 (older devices)
cargo build --target armv7-linux-androideabi --release
```

## Troubleshooting

### Error: "linker not found"

Make sure the NDK toolchain is in your PATH:

```powershell
# Windows
$env:PATH = "$env:ANDROID_NDK_HOME\toolchains\llvm\prebuilt\windows-x86_64\bin;$env:PATH"

# Linux/macOS
export PATH="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
```

### Error: "ANDROID_NDK_HOME not set"

Set the environment variable to point to your NDK installation:

```powershell
# Find your NDK location (usually in Android SDK)
# Windows: C:\Users\YourName\AppData\Local\Android\Sdk\ndk\<version>
# Linux: ~/Android/Sdk/ndk/<version>
# macOS: ~/Library/Android/sdk/ndk/<version>

$env:ANDROID_NDK_HOME = "path\to\ndk"
```

### Error: "target not installed"

Install the required Rust targets:

```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
```

## Integration with Gradle

The generated `.so` files will be automatically copied to the Android app's `jniLibs` directory during the Gradle build process. See the main project's `build.gradle.kts` for the integration configuration.

## Build Configuration

### Cargo.toml

The project is configured to build as a C dynamic library (`cdylib`) for Android:

```toml
[lib]
crate-type = ["cdylib", "rlib"]
```

### Release Optimizations

The release profile is optimized for size and performance:

```toml
[profile.release]
opt-level = "z"      # Optimize for size
lto = true           # Link-time optimization
codegen-units = 1    # Better optimization
strip = true         # Strip symbols
```

## Architecture Support

- **aarch64-linux-android**: ARM64 (64-bit) - Modern devices (Android 5.0+)
- **armv7-linux-androideabi**: ARMv7 (32-bit) - Older devices (Android 4.0+)

Optional architectures (for emulators/testing):
- **i686-linux-android**: x86 (32-bit)
- **x86_64-linux-android**: x86_64 (64-bit)
