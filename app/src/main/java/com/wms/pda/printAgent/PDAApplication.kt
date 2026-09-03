package com.wms.pda.printAgent

import android.app.Application
import android.util.Log
import java.io.File
import java.io.PrintWriter
import java.io.StringWriter
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Application subclass whose sole job is to install a global uncaught
 * exception handler as early as possible in the process lifetime, so any
 * unhandled Kotlin/Java exception - not just native Rust panics - leaves a
 * record in rust_agent_crash.log before the process dies.
 *
 * Previously the only crash-log plumbing was RustAgentService's
 * getRecentCrashLogs()/clearCrashLogs(), but nothing ever wrote to that
 * file, so a crash left no trace unless someone happened to be watching
 * `adb logcat` at the exact moment. This does not change how a crash is
 * handled (the previously-installed default handler still runs afterwards,
 * so the system's normal crash dialog/behavior is unaffected) - it only
 * makes sure the crash is recorded first.
 */
class PDAApplication : Application() {

    companion object {
        private const val TAG = "PDAApplication"
        const val CRASH_LOG_FILE = "rust_agent_crash.log"
        private const val MAX_LOG_SIZE_BYTES = 1024 * 1024L // 1MB, matches the Rust-side crash logger
    }

    override fun onCreate() {
        super.onCreate()

        val previousHandler = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
            try {
                writeCrashLog(thread, throwable)
            } catch (e: Exception) {
                // Best-effort diagnostics only - must never prevent the real
                // crash handler below from running.
                Log.e(TAG, "Failed to write crash log", e)
            }
            previousHandler?.uncaughtException(thread, throwable)
        }
    }

    private fun writeCrashLog(thread: Thread, throwable: Throwable) {
        val crashLogFile = File(filesDir, CRASH_LOG_FILE)
        if (crashLogFile.exists() && crashLogFile.length() > MAX_LOG_SIZE_BYTES) {
            crashLogFile.delete()
        }

        val stackTrace = StringWriter().also { sw ->
            throwable.printStackTrace(PrintWriter(sw))
        }.toString()

        val timestamp = SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS", Locale.US).format(Date())
        val entry = "[$timestamp] Uncaught exception on thread \"${thread.name}\":\n$stackTrace\n"

        crashLogFile.appendText(entry)
    }
}
