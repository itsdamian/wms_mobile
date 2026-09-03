// Rust Local Print Agent
// Entry point for the Android native library

#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::JClass;
#[cfg(target_os = "android")]
use jni::sys::jint;
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicBool, Ordering};

mod server;
pub mod bluetooth;
pub mod models;
mod middleware;
pub mod queue;
pub mod error;
mod logging;
mod config;
mod crash_log;

/// Guards against the native server being started more than once inside the
/// same process. The Android service currently has no way to gracefully
/// shut down the actix server started here (it's a JNI call, not a spawned
/// `Process`), so if the app is swiped from recents without the OS killing
/// the process, a second launch would call this entry point again while the
/// first server (and its tokio runtime, global logger, etc.) is still
/// running. Re-running that initialization is not safe (e.g. the global
/// logger can only be installed once), so we short-circuit here instead.
#[cfg(target_os = "android")]
static SERVER_STARTED: AtomicBool = AtomicBool::new(false);

/// JNI entry point for Android
///
/// Wrapped in `catch_unwind` because a panic unwinding across this
/// `extern "C"` boundary would otherwise abort the whole process (SIGABRT),
/// crashing the app instead of just failing this call.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_com_wms_pda_printAgent_RustAgentService_startRustServerNative(
    mut env: JNIEnv,
    _class: JClass,
    port: jint,
    config_path: jni::objects::JString,
) -> jint {
    // Get config path from JString up front - the crash logger needs it
    // (to know where to write rust_agent_crash.log) even in the panic
    // path below, and a panic hook can't safely re-borrow the JNIEnv.
    let config_path_str: String = env.get_string(&config_path)
        .map(|s| s.into())
        .unwrap_or_else(|_| {
            log::warn!("Failed to get config path, using default");
            String::new()
        });

    if !config_path_str.is_empty() {
        crash_log::init(&config_path_str);
    }
    crash_log::install_panic_hook();

    if SERVER_STARTED.swap(true, Ordering::SeqCst) {
        let msg = "startRustServerNative called again in the same process; ignoring";
        log::warn!("{}", msg);
        crash_log::write_entry(msg);
        return 0;
    }

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        start_server_inner(env, port, config_path_str)
    }));

    match result {
        Ok(code) => code,
        Err(_) => {
            let msg = "Panic caught while starting Rust server; reporting failure instead of aborting";
            log::error!("{}", msg);
            crash_log::write_entry(msg);
            SERVER_STARTED.store(false, Ordering::SeqCst);
            -1
        }
    }
}

#[cfg(target_os = "android")]
fn start_server_inner(env: JNIEnv, port: jint, config_path_str: String) -> jint {
    // Initialize JavaVM for Bluetooth JNI calls
    if let Ok(vm) = env.get_java_vm() {
        bluetooth::init_java_vm(vm);
        log::info!("JavaVM initialized for Bluetooth");
    } else {
        log::error!("Failed to get JavaVM");
    }

    // Initialize logger with environment-based configuration
    let log_level = logging::get_log_level_from_env();
    logging::init_logger_with_level(log_level);

    log::info!("Starting Rust Print Agent on port {}", port);

    // Initialize config manager if path is provided
    if !config_path_str.is_empty() {
        log::info!("Loading config from: {}", config_path_str);
        // Config will be loaded by server module
    }

    // Start the HTTP server
    match server::start_server(port as u16, config_path_str) {
        Ok(_) => {
            log::info!("Server started successfully");
            0
        }
        Err(e) => {
            log::error!("Failed to start server: {}", e);
            -1
        }
    }
}

#[cfg(not(target_os = "android"))]
fn main() {
    println!("This library is designed to run on Android");
}
