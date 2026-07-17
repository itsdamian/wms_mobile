package com.wms.pda.printAgent

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.os.Binder
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.app.NotificationCompat
import java.io.BufferedReader
import java.io.File
import java.io.InputStreamReader
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

/**
 * RustAgentService - Foreground Service
 * Hosts the Rust Agent process and ensures it runs continuously
 * Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6
 */
class RustAgentService : Service() {
    
    companion object {
        private const val TAG = "RustAgentService"
        private const val NOTIFICATION_ID = 1001
        private const val CHANNEL_ID = "rust_agent_channel"
        private const val CHANNEL_NAME = "Rust Print Agent"
        private const val CHANNEL_DESCRIPTION = "本地列印代理服務"
        private const val MAX_RESTART_ATTEMPTS = 3
        private const val RESTART_DELAY_MS = 2000L
        
        // Memory monitoring constants
        private const val MEMORY_WARNING_THRESHOLD_MB = 100
        private const val MEMORY_CHECK_INTERVAL_MS = 30000L // 30 seconds
        
        // Crash log file
        private const val CRASH_LOG_FILE = "rust_agent_crash.log"
        private const val MAX_CRASH_LOG_SIZE = 1024 * 1024 // 1MB
        
        // Load native library
        init {
            try {
                System.loadLibrary("rust_agent")
                Log.i(TAG, "Rust library loaded in companion object")
            } catch (e: UnsatisfiedLinkError) {
                Log.e(TAG, "Failed to load Rust library in companion object", e)
            }
        }
    }
    
    // JNI native method declaration
    // Made nullable to handle cases where JNI method is not available
    private fun startRustServer(port: Int, configPath: String): Int {
        return try {
            startRustServerNative(port, configPath)
        } catch (e: UnsatisfiedLinkError) {
            Log.e(TAG, "JNI method not available", e)
            -1
        }
    }
    
    private external fun startRustServerNative(port: Int, configPath: String): Int
    
    private var rustProcess: Process? = null
    private var monitorThread: Thread? = null
    private var memoryMonitorThread: Thread? = null
    private val isRunning = AtomicBoolean(false)
    private var restartAttempts = 0
    private var lastCrashTime: Long = 0
    
    // Fallback HTTP server
    private var simpleHttpServer: SimpleHttpServer? = null
    private var usingFallback = false
    
    // Binder for service binding
    private val binder = LocalBinder()
    
    /**
     * Local binder class for service binding
     */
    inner class LocalBinder : Binder() {
        fun getService(): RustAgentService = this@RustAgentService
    }
    
    /**
     * Returns the service status
     */
    fun isAgentRunning(): Boolean = isRunning.get()
    
    /**
     * Returns the number of restart attempts
     */
    fun getRestartAttempts(): Int = restartAttempts
    
    override fun onCreate() {
        super.onCreate()
        Log.i(TAG, "Service onCreate")
        
        // Create notification channel for Android 8+
        createNotificationChannel()
    }
    
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        Log.i(TAG, "Service onStartCommand")
        
        // Start as foreground service with notification
        val notification = buildNotification()
        startForeground(NOTIFICATION_ID, notification)
        
        Log.i(TAG, "Service started as foreground")
        
        // Start Rust Agent process
        startRustAgent()
        
        // Return START_STICKY to ensure service is restarted if killed by system
        return START_STICKY
    }
    
    override fun onBind(intent: Intent?): IBinder {
        Log.d(TAG, "Service onBind")
        return binder
    }
    
    override fun onDestroy() {
        Log.i(TAG, "Service onDestroy - cleaning up resources")
        
        // Stop Rust Agent process
        stopRustAgent()
        
        super.onDestroy()
    }
    
    /**
     * Creates notification channel for Android 8.0 (API 26) and above
     * Requirements: 4.1, 4.2
     */
    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                CHANNEL_NAME,
                NotificationManager.IMPORTANCE_LOW // Low importance to avoid sound/vibration
            ).apply {
                description = CHANNEL_DESCRIPTION
                setShowBadge(false)
                enableLights(false)
                enableVibration(false)
            }
            
            val notificationManager = getSystemService(NotificationManager::class.java)
            notificationManager?.createNotificationChannel(channel)
            
            Log.i(TAG, "Notification channel created: $CHANNEL_ID")
        }
    }
    
    /**
     * Builds the foreground notification
     * Requirements: 4.1, 4.2
     */
    private fun buildNotification(): Notification {
        // Create intent to open MainActivity when notification is tapped
        val notificationIntent = Intent(this, MainActivity::class.java)
        val pendingIntent = PendingIntent.getActivity(
            this,
            0,
            notificationIntent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        )
        
        // Build notification
        val notification = NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("WMS 列印代理")
            .setContentText("本地列印服務運行中")
            .setSmallIcon(android.R.drawable.ic_dialog_info) // TODO: Replace with custom icon
            .setContentIntent(pendingIntent)
            .setOngoing(true) // Prevent user from dismissing
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .build()
        
        Log.d(TAG, "Notification built")
        return notification
    }
    
    // ========== Rust Agent Process Management ==========
    // Requirements: 4.3, 4.4, 4.6
    
    /**
     * Starts the Rust Agent process
     * Requirements: 4.3
     */
    private fun startRustAgent() {
        if (isRunning.get()) {
            Log.w(TAG, "Rust Agent is already running")
            return
        }
        
        try {
            Log.i(TAG, "Starting Rust Agent via JNI...")
            
            // Load the Rust library
            try {
                System.loadLibrary("rust_agent")
                Log.d(TAG, "Rust library loaded successfully")
            } catch (e: UnsatisfiedLinkError) {
                Log.e(TAG, "Failed to load Rust library", e)
                scheduleRestart()
                return
            }
            
            // Get config path
            // Copy config from assets to files directory
            val configFile = File(filesDir, "config.json")
            if (!configFile.exists()) {
                try {
                    assets.open("config.json").use { input ->
                        configFile.outputStream().use { output ->
                            input.copyTo(output)
                        }
                    }
                    Log.d(TAG, "Config file copied to: ${configFile.absolutePath}")
                } catch (e: Exception) {
                    Log.e(TAG, "Failed to copy config file", e)
                }
            }
            
            val configPath = configFile.absolutePath
            Log.d(TAG, "Config path: $configPath")
            
            // Mark as running before starting the thread
            isRunning.set(true)
            restartAttempts = 0
            
            // Start the Rust server in a background thread
            Thread {
                try {
                    Log.i(TAG, "Calling Rust startServer via JNI...")
                    
                    // Call the JNI function to start the server
                    // This will block, so we run it in a background thread
                    val result = startRustServer(3100, configPath)
                    
                    if (result == 0) {
                        Log.i(TAG, "Rust server exited normally")
                    } else {
                        Log.e(TAG, "Rust server failed, exit code: $result")
                        Log.w(TAG, "Starting fallback Kotlin HTTP server...")
                        startFallbackServer()
                    }
                } catch (e: UnsatisfiedLinkError) {
                    Log.e(TAG, "JNI method not found, using fallback", e)
                    startFallbackServer()
                } catch (e: Exception) {
                    Log.e(TAG, "Error starting Rust server, using fallback", e)
                    startFallbackServer()
                }
            }.apply {
                name = "RustServerThread"
                isDaemon = true
                start()
            }
            
            Log.i(TAG, "Rust Agent thread started")
            
            // Start monitoring thread
            startProcessMonitor()
            
            // Start output reader thread
            startOutputReader()
            
            // Start memory monitoring
            startMemoryMonitor()
            
        } catch (e: Exception) {
            Log.e(TAG, "Failed to start Rust Agent", e)
            Log.w(TAG, "Starting fallback Kotlin HTTP server...")
            startFallbackServer()
        }
    }
    
    /**
     * Start fallback Kotlin HTTP server
     */
    private fun startFallbackServer() {
        try {
            if (simpleHttpServer == null) {
                simpleHttpServer = SimpleHttpServer(3100)
            }
            simpleHttpServer?.start()
            usingFallback = true
            isRunning.set(true)
            Log.i(TAG, "Fallback Kotlin HTTP server started on port 3100")
        } catch (e: Exception) {
            Log.e(TAG, "Failed to start fallback server", e)
            isRunning.set(false)
            scheduleRestart()
        }
    }
    
    /**
     * Stops the Rust Agent process gracefully
     * Requirements: 4.3
     */
    private fun stopRustAgent() {
        Log.i(TAG, "Stopping Rust Agent process...")
        
        isRunning.set(false)
        
        // Stop fallback server if running
        if (usingFallback) {
            simpleHttpServer?.stop()
            simpleHttpServer = null
            usingFallback = false
            Log.i(TAG, "Fallback server stopped")
        }
        
        // Stop monitor threads
        monitorThread?.interrupt()
        monitorThread = null
        
        stopMemoryMonitor()
        
        // Terminate Rust process
        rustProcess?.let { process ->
            try {
                // Try graceful shutdown first
                process.destroy()
                
                // Wait for process to terminate (with timeout)
                val terminated = process.waitFor()
                
                if (terminated == 0) {
                    Log.i(TAG, "Rust Agent stopped gracefully")
                } else {
                    Log.w(TAG, "Rust Agent exited with code: $terminated")
                }
                
            } catch (e: InterruptedException) {
                Log.w(TAG, "Interrupted while waiting for process termination")
                // Force kill if graceful shutdown fails
                process.destroyForcibly()
            } catch (e: Exception) {
                Log.e(TAG, "Error stopping Rust Agent", e)
                process.destroyForcibly()
            }
        }
        
        rustProcess = null
        Log.i(TAG, "Rust Agent process stopped")
    }
    
    /**
     * Starts a thread to monitor the Rust Agent process
     * Requirements: 4.4, 4.6
     */
    private fun startProcessMonitor() {
        monitorThread = thread(name = "RustAgentMonitor") {
            try {
                Log.d(TAG, "Process monitor thread started")
                
                val exitCode = rustProcess?.waitFor()
                
                Log.w(TAG, "Rust Agent process exited with code: $exitCode")
                
                isRunning.set(false)
                
                // Check if this was an unexpected crash
                if (exitCode != null && exitCode != 0) {
                    Log.e(TAG, "Rust Agent crashed with exit code: $exitCode")
                    
                    // Collect crash information
                    val errorOutput = try {
                        rustProcess?.errorStream?.bufferedReader()?.readText()
                    } catch (e: Exception) {
                        null
                    }
                    
                    collectCrashLog(exitCode, errorOutput)
                    scheduleRestart()
                } else {
                    Log.i(TAG, "Rust Agent exited normally")
                }
                
            } catch (e: InterruptedException) {
                Log.d(TAG, "Process monitor thread interrupted")
            } catch (e: Exception) {
                Log.e(TAG, "Error in process monitor", e)
                collectCrashLog(null, e.message)
                scheduleRestart()
            }
        }
    }
    
    /**
     * Starts a thread to read and log Rust Agent output
     */
    private fun startOutputReader() {
        thread(name = "RustAgentOutputReader") {
            try {
                rustProcess?.inputStream?.let { inputStream ->
                    BufferedReader(InputStreamReader(inputStream)).use { reader ->
                        var line: String?
                        while (reader.readLine().also { line = it } != null) {
                            Log.d(TAG, "[Rust Agent] $line")
                        }
                    }
                }
            } catch (e: Exception) {
                Log.e(TAG, "Error reading Rust Agent output", e)
            }
        }
    }
    
    /**
     * Schedules a restart of the Rust Agent with exponential backoff
     * Requirements: 4.4, 4.6
     */
    private fun scheduleRestart() {
        if (restartAttempts >= MAX_RESTART_ATTEMPTS) {
            Log.e(TAG, "Max restart attempts ($MAX_RESTART_ATTEMPTS) reached. Giving up.")
            updateNotificationError()
            return
        }
        
        restartAttempts++
        val delay = RESTART_DELAY_MS * restartAttempts
        
        Log.i(TAG, "Scheduling restart attempt $restartAttempts/$MAX_RESTART_ATTEMPTS in ${delay}ms")
        
        thread {
            try {
                Thread.sleep(delay)
                
                if (!isRunning.get()) {
                    Log.i(TAG, "Attempting to restart Rust Agent...")
                    startRustAgent()
                }
            } catch (e: InterruptedException) {
                Log.d(TAG, "Restart scheduling interrupted")
            }
        }
    }
    
    /**
     * Updates notification to show error state
     */
    private fun updateNotificationError() {
        val notification = NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("WMS 列印代理")
            .setContentText("服務啟動失敗，請重啟應用")
            .setSmallIcon(android.R.drawable.ic_dialog_alert)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_ERROR)
            .build()
        
        val notificationManager = getSystemService(NotificationManager::class.java)
        notificationManager?.notify(NOTIFICATION_ID, notification)
    }
    
    // ========== Crash Log Collection ==========
    // Requirements: 7.2
    
    /**
     * Collects crash information and writes to log file
     */
    private fun collectCrashLog(exitCode: Int?, errorOutput: String?) {
        try {
            val crashLogFile = File(filesDir, CRASH_LOG_FILE)
            
            // Check file size and rotate if needed
            if (crashLogFile.exists() && crashLogFile.length() > MAX_CRASH_LOG_SIZE) {
                Log.i(TAG, "Crash log file too large, rotating...")
                crashLogFile.delete()
            }
            
            val timestamp = java.text.SimpleDateFormat(
                "yyyy-MM-dd HH:mm:ss",
                java.util.Locale.getDefault()
            ).format(java.util.Date())
            
            val crashInfo = buildString {
                appendLine("=== Rust Agent Crash Report ===")
                appendLine("Timestamp: $timestamp")
                appendLine("Exit Code: $exitCode")
                appendLine("Restart Attempts: $restartAttempts")
                appendLine("Time Since Last Crash: ${System.currentTimeMillis() - lastCrashTime}ms")
                appendLine("Memory Usage: ${getMemoryUsageMB()}MB")
                appendLine()
                
                if (errorOutput != null) {
                    appendLine("Error Output:")
                    appendLine(errorOutput)
                    appendLine()
                }
                
                appendLine("=== End Report ===")
                appendLine()
            }
            
            crashLogFile.appendText(crashInfo)
            lastCrashTime = System.currentTimeMillis()
            
            Log.i(TAG, "Crash log written to: ${crashLogFile.absolutePath}")
            
        } catch (e: Exception) {
            Log.e(TAG, "Failed to write crash log", e)
        }
    }
    
    /**
     * Reads recent crash logs
     */
    fun getRecentCrashLogs(): String {
        return try {
            val crashLogFile = File(filesDir, CRASH_LOG_FILE)
            if (crashLogFile.exists()) {
                crashLogFile.readText()
            } else {
                "No crash logs available"
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to read crash logs", e)
            "Error reading crash logs: ${e.message}"
        }
    }
    
    /**
     * Clears crash logs
     */
    fun clearCrashLogs() {
        try {
            val crashLogFile = File(filesDir, CRASH_LOG_FILE)
            if (crashLogFile.exists()) {
                crashLogFile.delete()
                Log.i(TAG, "Crash logs cleared")
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to clear crash logs", e)
        }
    }
    
    // ========== Memory Monitoring ==========
    // Requirements: 7.3, 7.4
    
    /**
     * Starts memory monitoring thread
     */
    private fun startMemoryMonitor() {
        memoryMonitorThread = thread(name = "MemoryMonitor") {
            try {
                Log.d(TAG, "Memory monitor thread started")
                
                while (isRunning.get() && !Thread.currentThread().isInterrupted) {
                    Thread.sleep(MEMORY_CHECK_INTERVAL_MS)
                    
                    val memoryUsageMB = getMemoryUsageMB()
                    Log.d(TAG, "Current memory usage: ${memoryUsageMB}MB")
                    
                    if (memoryUsageMB > MEMORY_WARNING_THRESHOLD_MB) {
                        Log.w(TAG, "Memory usage high: ${memoryUsageMB}MB (threshold: ${MEMORY_WARNING_THRESHOLD_MB}MB)")
                        showMemoryWarningNotification(memoryUsageMB)
                        
                        // Suggest garbage collection
                        System.gc()
                    }
                }
                
                Log.d(TAG, "Memory monitor thread stopped")
                
            } catch (e: InterruptedException) {
                Log.d(TAG, "Memory monitor thread interrupted")
            } catch (e: Exception) {
                Log.e(TAG, "Error in memory monitor", e)
            }
        }
    }
    
    /**
     * Gets current memory usage in MB
     */
    private fun getMemoryUsageMB(): Long {
        val runtime = Runtime.getRuntime()
        val usedMemory = runtime.totalMemory() - runtime.freeMemory()
        return usedMemory / (1024 * 1024)
    }
    
    /**
     * Shows memory warning notification
     */
    private fun showMemoryWarningNotification(memoryUsageMB: Long) {
        val notification = NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("WMS 列印代理 - 記憶體警告")
            .setContentText("記憶體使用量過高: ${memoryUsageMB}MB")
            .setSmallIcon(android.R.drawable.ic_dialog_alert)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .build()
        
        val notificationManager = getSystemService(NotificationManager::class.java)
        notificationManager?.notify(NOTIFICATION_ID + 1, notification)
    }
    
    /**
     * Stops memory monitoring thread
     */
    private fun stopMemoryMonitor() {
        memoryMonitorThread?.interrupt()
        memoryMonitorThread = null
        Log.d(TAG, "Memory monitor stopped")
    }
}
