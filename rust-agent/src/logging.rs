// Logging configuration module
use env_logger::{Builder, Target};
use log::LevelFilter;
use std::io::Write;
use std::sync::Mutex;
use std::collections::VecDeque;

/// Maximum number of log entries to keep in memory
const MAX_LOG_ENTRIES: usize = 1000;

/// In-memory log buffer for rotation
static LOG_BUFFER: Mutex<Option<VecDeque<String>>> = Mutex::new(None);

/// Initialize the logging system with custom configuration
pub fn init_logger() {
    init_logger_with_level(LevelFilter::Info);
}

/// Initialize the logging system with a specific log level
///
/// Safe to call more than once within the same process (e.g. if the native
/// library is re-entered after the app was swiped from recents but the
/// process survived): `env_logger`'s global logger can only be installed
/// once, and calling `.init()` a second time panics. Since this function
/// runs inside a JNI entry point, a panic here would unwind into an
/// `extern "C"` boundary and abort the whole process (SIGABRT), crashing the
/// app. We use `.try_init()` instead, which returns an error instead of
/// panicking if a logger is already installed.
pub fn init_logger_with_level(level: LevelFilter) {
    // Initialize the log buffer
    {
        let mut buffer = LOG_BUFFER.lock().unwrap();
        *buffer = Some(VecDeque::with_capacity(MAX_LOG_ENTRIES));
    }

    let result = Builder::new()
        .target(Target::Stdout)
        .filter_level(level)
        .format(|buf, record| {
            let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
            let level = record.level();
            let target = record.target();
            let message = record.args();
            
            let log_line = format!(
                "[{}] {} [{}] {}",
                timestamp, level, target, message
            );

            // Add to in-memory buffer for rotation
            add_to_buffer(&log_line);

            writeln!(buf, "{}", log_line)
        })
        .try_init();

    match result {
        Ok(_) => log::info!("Logging system initialized with level: {:?}", level),
        Err(e) => log::warn!(
            "Logging system already initialized, skipping re-init (level: {:?}): {}",
            level, e
        ),
    }
}

/// Add a log entry to the in-memory buffer with rotation
fn add_to_buffer(entry: &str) {
    let mut buffer_guard = LOG_BUFFER.lock().unwrap();
    
    // Initialize buffer if not already done
    if buffer_guard.is_none() {
        *buffer_guard = Some(VecDeque::with_capacity(MAX_LOG_ENTRIES));
    }
    
    if let Some(buffer) = buffer_guard.as_mut() {
        // If buffer is full, remove oldest entry
        if buffer.len() >= MAX_LOG_ENTRIES {
            buffer.pop_front();
        }
        buffer.push_back(entry.to_string());
    }
}

/// Get recent log entries from the buffer
pub fn get_recent_logs(count: usize) -> Vec<String> {
    let mut buffer_guard = LOG_BUFFER.lock().unwrap();
    
    // Initialize buffer if not already done
    if buffer_guard.is_none() {
        *buffer_guard = Some(VecDeque::with_capacity(MAX_LOG_ENTRIES));
    }
    
    if let Some(buffer) = buffer_guard.as_ref() {
        let start = if buffer.len() > count {
            buffer.len() - count
        } else {
            0
        };
        return buffer.iter().skip(start).cloned().collect();
    }
    Vec::new()
}

/// Clear the log buffer
pub fn clear_logs() {
    let mut buffer_guard = LOG_BUFFER.lock().unwrap();
    
    // Initialize buffer if not already done
    if buffer_guard.is_none() {
        *buffer_guard = Some(VecDeque::with_capacity(MAX_LOG_ENTRIES));
    }
    
    if let Some(buffer) = buffer_guard.as_mut() {
        buffer.clear();
    }
    // Don't log here to avoid adding to buffer during tests
}

/// Get the current log buffer size
pub fn get_log_count() -> usize {
    let mut buffer_guard = LOG_BUFFER.lock().unwrap();
    
    // Initialize buffer if not already done
    if buffer_guard.is_none() {
        *buffer_guard = Some(VecDeque::with_capacity(MAX_LOG_ENTRIES));
    }
    
    if let Some(buffer) = buffer_guard.as_ref() {
        return buffer.len();
    }
    0
}

/// Log level configuration from environment
pub fn get_log_level_from_env() -> LevelFilter {
    match std::env::var("RUST_LOG") {
        Ok(level_str) => match level_str.to_lowercase().as_str() {
            "error" => LevelFilter::Error,
            "warn" => LevelFilter::Warn,
            "info" => LevelFilter::Info,
            "debug" => LevelFilter::Debug,
            "trace" => LevelFilter::Trace,
            _ => LevelFilter::Info,
        },
        Err(_) => LevelFilter::Info,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_log_level_from_env() {
        // Test default
        std::env::remove_var("RUST_LOG");
        assert_eq!(get_log_level_from_env(), LevelFilter::Info);

        // Test error level
        std::env::set_var("RUST_LOG", "error");
        assert_eq!(get_log_level_from_env(), LevelFilter::Error);

        // Test warn level
        std::env::set_var("RUST_LOG", "warn");
        assert_eq!(get_log_level_from_env(), LevelFilter::Warn);

        // Test info level
        std::env::set_var("RUST_LOG", "info");
        assert_eq!(get_log_level_from_env(), LevelFilter::Info);

        // Test debug level
        std::env::set_var("RUST_LOG", "debug");
        assert_eq!(get_log_level_from_env(), LevelFilter::Debug);

        // Test trace level
        std::env::set_var("RUST_LOG", "trace");
        assert_eq!(get_log_level_from_env(), LevelFilter::Trace);

        // Test invalid level defaults to info
        std::env::set_var("RUST_LOG", "invalid");
        assert_eq!(get_log_level_from_env(), LevelFilter::Info);

        // Cleanup
        std::env::remove_var("RUST_LOG");
    }

    #[test]
    fn test_log_buffer_rotation() {
        // Initialize with a small buffer for testing
        clear_logs();

        // Add entries beyond MAX_LOG_ENTRIES
        for i in 0..MAX_LOG_ENTRIES + 10 {
            add_to_buffer(&format!("Log entry {}", i));
        }

        // Buffer should not exceed MAX_LOG_ENTRIES
        let count = get_log_count();
        assert!(count <= MAX_LOG_ENTRIES);
    }

    #[test]
    fn test_get_recent_logs() {
        clear_logs();

        // Add some test entries
        for i in 0..10 {
            add_to_buffer(&format!("Test log {}", i));
        }

        // Get last 5 logs
        let recent = get_recent_logs(5);
        assert_eq!(recent.len(), 5);
        assert!(recent[0].contains("Test log 5"));
        assert!(recent[4].contains("Test log 9"));
    }

    #[test]
    fn test_get_recent_logs_more_than_available() {
        clear_logs();

        // Add 5 entries
        for i in 0..5 {
            add_to_buffer(&format!("Test log {}", i));
        }

        // Request 10 logs (more than available)
        let recent = get_recent_logs(10);
        assert!(recent.len() >= 5); // At least 5, may have more from other tests
        
        // Verify our entries are present
        let our_entries: Vec<_> = recent.iter()
            .filter(|s| s.contains("Test log"))
            .collect();
        assert_eq!(our_entries.len(), 5);
    }

    #[test]
    fn test_clear_logs() {
        // Add some entries
        for i in 0..10 {
            add_to_buffer(&format!("Test log {}", i));
        }

        assert!(get_log_count() > 0);

        // Clear logs
        clear_logs();

        // Buffer should be empty
        assert_eq!(get_log_count(), 0);
    }

    #[test]
    fn test_get_log_count() {
        clear_logs();
        assert_eq!(get_log_count(), 0);

        add_to_buffer("Test 1");
        assert_eq!(get_log_count(), 1);

        add_to_buffer("Test 2");
        assert_eq!(get_log_count(), 2);

        clear_logs();
        assert_eq!(get_log_count(), 0);
    }

    #[test]
    fn test_log_buffer_capacity() {
        clear_logs();

        // Fill buffer to capacity
        for i in 0..MAX_LOG_ENTRIES {
            add_to_buffer(&format!("Entry {}", i));
        }

        let count_before = get_log_count();
        assert!(count_before <= MAX_LOG_ENTRIES);

        // Add one more - should rotate
        add_to_buffer("New entry");
        let count_after = get_log_count();
        assert!(count_after <= MAX_LOG_ENTRIES);

        // New entry should be present
        let logs = get_recent_logs(MAX_LOG_ENTRIES);
        let has_new_entry = logs.iter().any(|s| s.contains("New entry"));
        assert!(has_new_entry, "New entry should be in the buffer");
    }
}
