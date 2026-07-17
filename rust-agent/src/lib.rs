// Rust Local Print Agent
// Entry point for the Android native library

#[cfg(target_os = "android")]
use jni::JNIEnv;
#[cfg(target_os = "android")]
use jni::objects::JClass;
#[cfg(target_os = "android")]
use jni::sys::jint;

mod server;
pub mod bluetooth;
pub mod models;
mod middleware;
pub mod queue;
pub mod error;
mod logging;
mod config;

/// JNI entry point for Android
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_com_wms_pda_printAgent_RustAgentService_startRustServerNative(
    mut env: JNIEnv,
    _class: JClass,
    port: jint,
    config_path: jni::objects::JString,
) -> jint {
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
    
    // Get config path from JString
    let config_path_str: String = env.get_string(&config_path)
        .map(|s| s.into())
        .unwrap_or_else(|_| {
            log::warn!("Failed to get config path, using default");
            String::new()
        });
    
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
