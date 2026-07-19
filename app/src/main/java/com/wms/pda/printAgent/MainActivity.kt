package com.wms.pda.printAgent

import android.Manifest
import android.annotation.SuppressLint
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.os.Build
import android.os.Bundle
import android.os.IBinder
import android.util.Log
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/**
 * MainActivity - WebView container
 * Handles permission requests, WebView initialization, and service management
 * Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 4.1
 */
class MainActivity : AppCompatActivity() {
    
    private lateinit var permissionManager: PermissionManager
    private lateinit var configManager: ConfigManager
    private lateinit var webView: WebView
    private var rustAgentService: RustAgentService? = null
    private var serviceBound = false
    private var loadedWmsUrl: String? = null
    
    companion object {
        private const val TAG = "MainActivity"
        private const val NOTIFICATION_PERMISSION_REQUEST_CODE = 1002
    }
    
    /**
     * Service connection for binding to RustAgentService
     */
    private val serviceConnection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
            Log.i(TAG, "Service connected")
            val binder = service as RustAgentService.LocalBinder
            rustAgentService = binder.getService()
            serviceBound = true
            
            // Check service status
            val isRunning = rustAgentService?.isAgentRunning() ?: false
            Log.i(TAG, "Rust Agent running: $isRunning")
        }
        
        override fun onServiceDisconnected(name: ComponentName?) {
            Log.w(TAG, "Service disconnected")
            rustAgentService = null
            serviceBound = false
        }
    }
    
    // Diagnostic mode trigger
    private var volumeDownPressCount = 0
    private var lastVolumeDownPressTime = 0L
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        
        // Initialize WebView reference
        webView = findViewById(R.id.webView)
        
        // Initialize config manager
        configManager = ConfigManager(this)
        
        // Initialize permission manager
        permissionManager = PermissionManager(this)
        permissionManager.setPermissionCallback(object : PermissionManager.PermissionCallback {
            override fun onPermissionsGranted() {
                Log.i(TAG, "Bluetooth permissions granted")
                Toast.makeText(
                    this@MainActivity,
                    "藍芽權限已授予",
                    Toast.LENGTH_SHORT
                ).show()
                // Continue with app initialization
                initializeApp()
            }
            
            override fun onPermissionsDenied(deniedPermissions: List<String>) {
                Log.w(TAG, "Bluetooth permissions denied: $deniedPermissions")
                Toast.makeText(
                    this@MainActivity,
                    "藍芽權限被拒絕，列印功能將無法使用",
                    Toast.LENGTH_LONG
                ).show()
                // Still initialize WebView even without Bluetooth permissions
                initializeApp()
            }
        })
        
        // Check and request permissions
        checkBluetoothPermissions()
    }
    
    /**
     * Checks if Bluetooth permissions are granted, requests if not
     */
    private fun checkBluetoothPermissions() {
        if (permissionManager.hasBluetoothPermissions()) {
            Log.i(TAG, "Bluetooth permissions already granted")
            initializeApp()
        } else {
            Log.i(TAG, "Requesting Bluetooth permissions")
            permissionManager.showPermissionExplanationDialog()
        }
    }
    
    /**
     * Handles permission request results
     */
    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        permissionManager.onRequestPermissionsResult(requestCode, permissions, grantResults)
    }
    
    /**
     * Initializes the app after permissions are granted
     */
    private fun initializeApp() {
        Log.i(TAG, "Initializing app...")
        requestNotificationPermissionIfNeeded()
        setupWebView()
        loadWmsFrontend()
        startRustAgentService()
    }

    /**
     * On Android 13+ (API 33), posted notifications (including the
     * foreground service's) are silently suppressed unless this runtime
     * permission is granted. Not fatal if denied - the service still runs,
     * the notification just won't be visible.
     */
    private fun requestNotificationPermissionIfNeeded() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            ActivityCompat.requestPermissions(
                this,
                arrayOf(Manifest.permission.POST_NOTIFICATIONS),
                NOTIFICATION_PERMISSION_REQUEST_CODE
            )
        }
    }
    
    /**
     * Configures WebView settings and client
     * Requirements: 1.1, 1.2, 1.3, 1.5
     */
    @SuppressLint("SetJavaScriptEnabled")
    private fun setupWebView() {
        Log.i(TAG, "Setting up WebView")
        
        // Enable WebView debugging for Chrome DevTools
        WebView.setWebContentsDebuggingEnabled(true)
        Log.i(TAG, "WebView debugging enabled")
        
        // Add JavaScript Bridge for printing
        webView.addJavascriptInterface(PrintBridge(), "AndroidPrint")
        Log.i(TAG, "JavaScript Bridge added: window.AndroidPrint")
        
        // Configure WebView settings
        webView.settings.apply {
            // Enable JavaScript (Required for modern web apps)
            javaScriptEnabled = true
            
            // Enable DOM storage (Required for localStorage/sessionStorage)
            domStorageEnabled = true
            
            // Allow Mixed Content (HTTPS page accessing HTTP localhost)
            mixedContentMode = WebSettings.MIXED_CONTENT_ALWAYS_ALLOW
            
            // Disable file access for security
            allowFileAccess = false
            allowContentAccess = false
            
            // Enable zoom controls
            setSupportZoom(true)
            builtInZoomControls = true
            displayZoomControls = false
            
            // Improve rendering
            useWideViewPort = true
            loadWithOverviewMode = true
            
            // Enable caching for better performance
            cacheMode = WebSettings.LOAD_DEFAULT
            
            // Set user agent (optional, for debugging)
            userAgentString = "${userAgentString} WMSPrintAgent/1.0"
        }
        
        // Set custom WebViewClient to handle page loading and errors
        webView.webViewClient = CustomWebViewClient()
        
        Log.i(TAG, "WebView configuration completed")
    }
    
    /**
     * Loads the WMS frontend URL
     */
    private fun loadWmsFrontend() {
        val config = configManager.loadConfig()
        Log.i(TAG, "Loading WMS frontend: ${config.wmsFrontendUrl}")
        loadedWmsUrl = config.wmsFrontendUrl
        webView.loadUrl(config.wmsFrontendUrl)
    }

    /**
     * Re-reads config.json and reloads the WebView if the WMS frontend URL
     * was changed (e.g. via the diagnostic tool) since it was last loaded,
     * so the change takes effect without restarting the app.
     */
    private fun reloadWmsFrontendIfChanged() {
        val currentUrl = loadedWmsUrl ?: return
        val newUrl = configManager.loadConfig().wmsFrontendUrl
        if (newUrl != currentUrl) {
            Log.i(TAG, "WMS frontend URL changed, reloading: $newUrl")
            loadedWmsUrl = newUrl
            webView.loadUrl(newUrl)
        }
    }
    
    // ========== Service Management ==========
    // Requirements: 4.1
    
    /**
     * Starts the RustAgentService as a foreground service
     */
    private fun startRustAgentService() {
        Log.i(TAG, "Starting RustAgentService...")
        
        val serviceIntent = Intent(this, RustAgentService::class.java)
        
        // Start service as foreground service (required for Android 8+)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(serviceIntent)
        } else {
            startService(serviceIntent)
        }
        
        // Bind to service to query status
        bindService(serviceIntent, serviceConnection, Context.BIND_AUTO_CREATE)
        
        Log.i(TAG, "RustAgentService start requested")
    }
    
    /**
     * Stops the RustAgentService
     */
    private fun stopRustAgentService() {
        Log.i(TAG, "Stopping RustAgentService...")
        
        // Unbind from service
        if (serviceBound) {
            unbindService(serviceConnection)
            serviceBound = false
        }
        
        // Stop service
        val serviceIntent = Intent(this, RustAgentService::class.java)
        stopService(serviceIntent)
        
        Log.i(TAG, "RustAgentService stop requested")
    }
    
    /**
     * Custom WebViewClient to handle page loading events and errors
     * Requirements: 1.1, 1.3
     */
    private inner class CustomWebViewClient : WebViewClient() {
        
        override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
            super.onPageStarted(view, url, favicon)
            Log.d(TAG, "Page loading started: $url")
        }
        
        override fun onPageFinished(view: WebView?, url: String?) {
            super.onPageFinished(view, url)
            Log.i(TAG, "Page loading finished: $url")
        }
        
        override fun onReceivedError(
            view: WebView?,
            request: WebResourceRequest?,
            error: WebResourceError?
        ) {
            super.onReceivedError(view, request, error)
            
            val errorMessage = "WebView error: ${error?.description} (Code: ${error?.errorCode})"
            Log.e(TAG, errorMessage)
            
            // Only show error for main frame failures
            if (request?.isForMainFrame == true) {
                Toast.makeText(
                    this@MainActivity,
                    "頁面載入失敗: ${error?.description}",
                    Toast.LENGTH_LONG
                ).show()
            }
        }
        
        override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
            val url = request?.url?.toString()
            Log.d(TAG, "URL loading: $url")
            
            // Allow all URLs to load in the WebView
            // In production, you might want to restrict to specific domains
            return false
        }
    }
    
    // ========== Lifecycle Management ==========
    // Requirements: 1.4
    
    override fun onResume() {
        super.onResume()
        Log.d(TAG, "onResume: Resuming WebView")
        webView.onResume()
        webView.resumeTimers()
        reloadWmsFrontendIfChanged()
    }
    
    override fun onPause() {
        super.onPause()
        Log.d(TAG, "onPause: Pausing WebView")
        webView.onPause()
        webView.pauseTimers()
    }
    
    override fun onBackPressed() {
        // Handle WebView navigation history
        if (webView.canGoBack()) {
            Log.d(TAG, "onBackPressed: Navigating back in WebView")
            webView.goBack()
        } else {
            Log.d(TAG, "onBackPressed: Exiting app")
            super.onBackPressed()
        }
    }
    
    /**
     * Handle volume key press for diagnostic mode
     * Press volume down 5 times within 3 seconds to open diagnostic tool
     */
    override fun onKeyDown(keyCode: Int, event: android.view.KeyEvent?): Boolean {
        if (keyCode == android.view.KeyEvent.KEYCODE_VOLUME_DOWN) {
            val currentTime = System.currentTimeMillis()
            
            if (currentTime - lastVolumeDownPressTime < 3000) {
                volumeDownPressCount++
                
                if (volumeDownPressCount >= 5) {
                    // Open diagnostic activity
                    Log.i(TAG, "Opening diagnostic activity via volume key")
                    startActivity(Intent(this, DiagnosticActivity::class.java))
                    volumeDownPressCount = 0
                    
                    Toast.makeText(
                        this,
                        "正在打開診斷工具...",
                        Toast.LENGTH_SHORT
                    ).show()
                    
                    return true
                } else {
                    Toast.makeText(
                        this,
                        "再按 ${5 - volumeDownPressCount} 次打開診斷工具",
                        Toast.LENGTH_SHORT
                    ).show()
                }
            } else {
                volumeDownPressCount = 1
                Toast.makeText(
                    this,
                    "再按 4 次打開診斷工具",
                    Toast.LENGTH_SHORT
                ).show()
            }
            
            lastVolumeDownPressTime = currentTime
            return true
        }
        
        return super.onKeyDown(keyCode, event)
    }
    
    override fun onDestroy() {
        Log.d(TAG, "onDestroy: Cleaning up WebView resources")
        
        // Unbind from service
        if (serviceBound) {
            unbindService(serviceConnection)
            serviceBound = false
        }
        
        // Clean up WebView to prevent memory leaks
        try {
            // Remove WebView from parent
            val parent = webView.parent
            if (parent != null && parent is android.view.ViewGroup) {
                parent.removeView(webView)
            }
            
            // Stop loading and clear
            webView.stopLoading()
            webView.clearHistory()
            webView.clearCache(true)
            webView.loadUrl("about:blank")
            
            // Remove callbacks and destroy
            webView.removeAllViews()
            webView.destroy()
            
            Log.i(TAG, "WebView cleanup completed")
        } catch (e: Exception) {
            Log.e(TAG, "Error during WebView cleanup", e)
        }
        
        super.onDestroy()
    }
}
