# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

PDA Local Print Agent — a decentralized WMS (warehouse management system) label-printing solution. An Android app hosts a WebView pointed at the WMS web frontend, and bundles a Rust HTTP agent (running in-process via JNI) that talks to a Bluetooth SPP label printer directly from the device. This lets each PDA print without round-tripping through a centralized print queue (target latency < 500ms).

Two modules:
- `app/` — Android app (Kotlin), package `com.wms.pda.printAgent`
- `rust-agent/` — Rust library cross-compiled to `.so` and loaded via JNI

Primary docs are in Traditional Chinese: `README.md` is the canonical overview; `docs/` has per-topic guides (signing, configuration, troubleshooting, testing, deployment checklist).

## Build commands

Requires JDK 11+, Android SDK, Android NDK (`ANDROID_NDK_HOME` set), and Rust with the Android targets installed:
```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
```

```bash
# Full release build (Rust cross-compile + Gradle) — Windows only script, see manual steps below on macOS/Linux
./build-release.ps1

# Rust cross-compilation (manual, macOS/Linux)
cd rust-agent
./build-android.sh                 # builds aarch64 + armv7 release .so, verifies output

# Android build — Gradle's preBuild task depends on copyRustLibs, which depends on
# buildRustAll (buildRustAarch64 + buildRustArmv7), so a plain assembleRelease/Debug
# also cross-compiles and copies the Rust libs into app/src/main/jniLibs automatically
./gradlew assembleDebug             # app/build/outputs/apk/debug/app-debug.apk
./gradlew assembleRelease           # app/build/outputs/apk/release/app-release-unsigned.apk (unsigned)
```

Release builds currently have `isMinifyEnabled = false` / `isShrinkResources = false` in `app/build.gradle.kts` (R8 had issues with resource processing) — intentional, not an oversight.

There is no signing config wired into Gradle yet; signing is a manual post-build step (see `docs/signing-guide.md`):
```bash
apksigner sign --ks <keystore>.jks --ks-key-alias <alias> \
  --out app-release-signed.apk app/build/outputs/apk/release/app-release-unsigned.apk
apksigner verify app-release-signed.apk
```

## Test commands

```bash
# Android unit tests (JVM, Robolectric) — app/src/test
./gradlew test

# Android instrumented tests (needs a connected device/emulator) — app/src/androidTest
./gradlew connectedAndroidTest

# Run a single Kotlin test class
./gradlew test --tests "com.wms.pda.printAgent.ConfigManagerTest"

# Rust tests
cd rust-agent
cargo test --release
cargo test --release --test integration_test
cargo test --release --test performance_test
```

## Architecture

### Process/threading model
- `MainActivity` is a thin WebView container. It loads `config.json`'s `wms_frontend_url`, injects a JS bridge (`window.AndroidPrint`, backed by `PrintBridge`), and starts `RustAgentService` as a foreground service (required on Android 8+, `foregroundServiceType="connectedDevice"`).
- `RustAgentService` loads `librust_agent.so` and calls the JNI entry point `startRustServerNative(port, configPath)` on a background thread — this call blocks for the lifetime of the Rust HTTP server. The service also runs separate monitor threads for process supervision, log draining, memory monitoring (warns >100MB), and crash-log capture (`rust_agent_crash.log` in app files dir, rotated at 1MB).
- If the JNI/Rust path fails for any reason (`UnsatisfiedLinkError`, exception, non-zero return), the service falls back to `SimpleHttpServer`, a pure-Kotlin HTTP server implementing the same `/health` and `/print` contract, so printing keeps working without the native lib.
- Crash recovery: exponential backoff restart, capped at `MAX_RESTART_ATTEMPTS = 3`.

### Two ways JS reaches the printer
There are two parallel print paths that both terminate at `BluetoothPrinterManager` — know which one a given bug report is about:
1. **WebView JS bridge**: `window.AndroidPrint.print(zpl)` → `PrintBridge` (Kotlin `@JavascriptInterface`) → `BluetoothPrinterManager` directly. Synchronous, no HTTP involved.
2. **Rust HTTP agent**: WMS frontend `fetch('http://127.0.0.1:3100/print', ...)` → `rust-agent` actix-web server (`server.rs`, routes `/health` and `/print`) → JNI calls into `BluetoothJniBridge` (Kotlin, static methods called from Rust) → same `BluetoothPrinterManager` singleton.

`BluetoothJniBridge` is the JNI-facing side (Rust → Kotlin); `RustAgent`/`RustAgentService`'s `startRustServerNative` is the reverse direction (Kotlin → Rust). Both directions go through the same native library.

The Rust HTTP server binds/accepts only `127.0.0.1` (see `middleware.rs`) — it is intentionally not reachable from outside the device; there's no auth because localhost-only is the security boundary.

### Config
- Shipped default lives at `app/src/main/assets/config.json`; `ConfigManager` copies it to the app's private files dir (`/data/data/com.wms.pda.printAgent/files/config.json`) on first run and reads/writes it from there afterward. `config.example.json` at repo root documents the schema.
- The Rust side (`config.rs`) polls/reloads this same file for hot-reload (picks up changes within ~5s) — when changing config handling, keep both `ConfigManager.kt` (Kotlin schema/defaults) and `rust-agent/src/config.rs` (Rust schema/defaults + hot-reload) in sync.
- `DiagnosticActivity` (triggered by pressing volume-down 5x within 3s on `MainActivity`) provides an in-app config editor/validator for field techs, backed by `DiagnosticConfigValidationTest`.

### Rust agent module layout (`rust-agent/src/`)
- `lib.rs` — JNI entry point only (`#[cfg(target_os = "android")]`), delegates to `server::start_server`
- `server.rs` — actix-web app, `/health` + `/print` handlers
- `bluetooth.rs` — holds the `JavaVM` (captured from the JNI env at startup) and calls back into `BluetoothJniBridge` static methods
- `queue.rs` — print request queueing
- `middleware.rs` — localhost-only request filtering
- `config.rs` — config file loading + hot-reload
- `logging.rs` — env-configurable log level
- `error.rs` — error types / HTTP error mapping
- `models.rs` — request/response structs

Cross-compilation targets are `aarch64-linux-android` (primary) and `armv7-linux-androideabi` (older devices); target linker/ar config lives in `rust-agent/.cargo/config.toml` and expects NDK toolchain binaries on `PATH`.

### Versioning
`versionCode`/`versionName` are hardcoded in `app/build.gradle.kts` (`defaultConfig`) — bump both manually before a release build, there's no automated versioning.
