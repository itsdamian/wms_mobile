// Crash log capture for the native (Rust) side.
//
// The JNI entry point (lib.rs) wraps server startup in `catch_unwind` so a
// panic can't abort the whole process (SIGABRT), but a caught panic still
// means something went wrong and the print agent silently failed to start.
// Without a persisted record, the only way to see what happened was `adb
// logcat` at the exact moment of the crash. This module writes panic
// details to the same `rust_agent_crash.log` file that
// `RustAgentService.getRecentCrashLogs()` (Kotlin side) already reads, so a
// field technician can pull the file (or a future diagnostic screen can
// display it) after the fact.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const CRASH_LOG_FILE: &str = "rust_agent_crash.log";
const MAX_LOG_SIZE_BYTES: u64 = 1024 * 1024; // 1MB, matches the Kotlin side's stated rotation size

static CRASH_LOG_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Records the app's private files directory so `write_entry`/the panic
/// hook can find `rust_agent_crash.log` without needing JNI access (a panic
/// hook may run in a context where borrowing the `JNIEnv` again isn't
/// possible). Derived from `config_path` (`<filesDir>/config.json`), which
/// is already passed into the JNI entry point. Safe to call more than once;
/// the latest value wins.
pub fn init(config_path: &str) {
    if let Some(dir) = Path::new(config_path).parent() {
        *CRASH_LOG_DIR.lock().unwrap() = Some(dir.to_path_buf());
    }
}

/// Installs a panic hook that appends the panic message/location to
/// `rust_agent_crash.log` before falling through to the default hook
/// (which still prints to stderr / logcat as before). Safe to call more
/// than once - `std::panic::set_hook` just replaces the previous hook.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        write_entry(&format!("PANIC: {}", info));
        default_hook(info);
    }));
}

/// Appends a timestamped line to `rust_agent_crash.log`. A no-op if `init`
/// hasn't been called yet (nothing we can do without knowing the directory)
/// or if the write fails for any reason - this is best-effort diagnostics,
/// it must never itself become a new crash source.
pub fn write_entry(message: &str) {
    let dir = match CRASH_LOG_DIR.lock().unwrap().clone() {
        Some(d) => d,
        None => return,
    };
    let path = dir.join(CRASH_LOG_FILE);
    rotate_if_needed(&path);

    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "[{}] {}", timestamp, message);
    }
}

/// Simple size-based rotation: once the file crosses the threshold, drop it
/// and start fresh rather than maintaining a ring buffer - crash logs are
/// meant for "what just happened", not long-term history.
fn rotate_if_needed(path: &Path) {
    if let Ok(meta) = std::fs::metadata(path) {
        if meta.len() > MAX_LOG_SIZE_BYTES {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::MutexGuard;

    // These tests share the process-global CRASH_LOG_DIR static, so they
    // must not run concurrently with each other.
    fn lock_dir() -> MutexGuard<'static, Option<PathBuf>> {
        CRASH_LOG_DIR.lock().unwrap()
    }

    #[test]
    fn write_entry_is_noop_without_init() {
        {
            let mut guard = lock_dir();
            *guard = None;
        }
        // Should not panic even though nothing is initialized.
        write_entry("should not be written anywhere");
    }

    #[test]
    fn init_and_write_entry_creates_file() {
        let tmp = tempfile::tempdir().unwrap();
        let config_path = tmp.path().join("config.json");

        init(config_path.to_str().unwrap());
        write_entry("test crash message");

        let log_path = tmp.path().join(CRASH_LOG_FILE);
        let contents = std::fs::read_to_string(&log_path).unwrap();
        assert!(contents.contains("test crash message"));

        // Reset the shared static so other tests aren't affected.
        let mut guard = lock_dir();
        *guard = None;
    }

    #[test]
    fn rotate_if_needed_drops_oversized_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(CRASH_LOG_FILE);
        std::fs::write(&path, vec![0u8; (MAX_LOG_SIZE_BYTES + 1) as usize]).unwrap();

        rotate_if_needed(&path);

        assert!(!path.exists());
    }
}
