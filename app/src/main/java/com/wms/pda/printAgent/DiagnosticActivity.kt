package com.wms.pda.printAgent

import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.os.Bundle
import android.text.InputType
import android.widget.Button
import android.widget.EditText
import android.widget.ScrollView
import android.widget.TextView
import android.widget.LinearLayout
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import java.io.File
import java.text.SimpleDateFormat
import java.util.*

/**
 * 診斷活動 - 用於遠程診斷藍牙連接問題
 * 可以在沒有 adb 的情況下查看日誌和狀態
 */
class DiagnosticActivity : AppCompatActivity() {
    
    private lateinit var logTextView: TextView
    private lateinit var statusTextView: TextView
    private lateinit var macAddressInput: EditText
    private lateinit var wmsUrlInput: EditText
    private val logBuilder = StringBuilder()
    
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        
        // 創建 UI
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(32, 32, 32, 32)
        }
        
        // 標題
        val title = TextView(this).apply {
            text = "藍牙診斷工具"
            textSize = 24f
            setPadding(0, 0, 0, 32)
        }
        layout.addView(title)
        
        // 狀態區域
        statusTextView = TextView(this).apply {
            text = "正在檢查..."
            textSize = 14f
            setPadding(16, 16, 16, 16)
            setBackgroundColor(0xFFEEEEEE.toInt())
        }
        layout.addView(statusTextView)
        
        // 設定區塊
        val dividerTop = android.view.View(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 2
            ).also { it.setMargins(0, 24, 0, 0) }
            setBackgroundColor(0xFFCCCCCC.toInt())
        }
        layout.addView(dividerTop)

        val configTitle = TextView(this).apply {
            text = "⚙ 設定"
            textSize = 18f
            setPadding(0, 16, 0, 8)
        }
        layout.addView(configTitle)

        val macLabel = TextView(this).apply {
            text = "藍牙標籤機 MAC 地址"
            textSize = 13f
            setPadding(0, 8, 0, 4)
        }
        layout.addView(macLabel)

        macAddressInput = EditText(this).apply {
            inputType = InputType.TYPE_CLASS_TEXT
            hint = "DC:0D:30:EF:00:DB"
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
        }
        layout.addView(macAddressInput)

        val urlLabel = TextView(this).apply {
            text = "WMS 前端 URL"
            textSize = 13f
            setPadding(0, 12, 0, 4)
        }
        layout.addView(urlLabel)

        wmsUrlInput = EditText(this).apply {
            inputType = InputType.TYPE_TEXT_VARIATION_URI
            hint = "http://192.168.1.122:8080"
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
        }
        layout.addView(wmsUrlInput)

        Button(this).apply {
            text = "儲存設定"
            setOnClickListener { saveConfigFromUI() }
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).also { it.setMargins(0, 12, 0, 0) }
            layout.addView(this)
        }

        val dividerBottom = android.view.View(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 2
            ).also { it.setMargins(0, 16, 0, 0) }
            setBackgroundColor(0xFFCCCCCC.toInt())
        }
        layout.addView(dividerBottom)

        // 按鈕區域 - 使用垂直布局以確保所有按鈕都可見
        val buttonLayout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, 16, 0, 16)
        }
        
        // 第一行按鈕
        val row1 = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        
        Button(this).apply {
            text = "檢查狀態"
            setOnClickListener { checkStatus() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row1.addView(this)
        }
        
        Button(this).apply {
            text = "檢查服務"
            setOnClickListener { checkRustService() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row1.addView(this)
        }
        
        buttonLayout.addView(row1)
        
        // 第二行按鈕
        val row2 = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        
        Button(this).apply {
            text = "測試連接"
            setOnClickListener { testConnection() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row2.addView(this)
        }
        
        Button(this).apply {
            text = "測試列印"
            setOnClickListener { testPrint() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row2.addView(this)
        }
        
        buttonLayout.addView(row2)
        
        // 第三行按鈕
        val row3 = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        
        Button(this).apply {
            text = "測試 WebView"
            setOnClickListener { testWebView() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row3.addView(this)
        }
        
        Button(this).apply {
            text = "清除日誌"
            setOnClickListener { clearLog() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row3.addView(this)
        }
        
        buttonLayout.addView(row3)

        // 第四行按鈕 - 閃退紀錄（不需要 adb/root 即可查看，供無法接電腦的場域使用）
        val row4 = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }

        Button(this).apply {
            text = "查看閃退紀錄"
            setOnClickListener { viewCrashLog() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row4.addView(this)
        }

        Button(this).apply {
            text = "清除閃退紀錄"
            setOnClickListener { clearCrashLog() }
            layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
            row4.addView(this)
        }

        buttonLayout.addView(row4)

        layout.addView(buttonLayout)
        
        // 日誌區域
        val scrollView = ScrollView(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                0,
                1f
            )
        }
        
        logTextView = TextView(this).apply {
            text = "日誌將顯示在這裡...\n"
            textSize = 12f
            setPadding(16, 16, 16, 16)
            setBackgroundColor(0xFF000000.toInt())
            setTextColor(0xFF00FF00.toInt())
        }
        
        scrollView.addView(logTextView)
        layout.addView(scrollView)
        
        setContentView(layout)

        // 載入設定到 UI
        loadConfigToUI()

        // 自動檢查狀態
        checkStatus()
    }
    
    private fun log(message: String) {
        val timestamp = SimpleDateFormat("HH:mm:ss", Locale.getDefault()).format(Date())
        val logMessage = "[$timestamp] $message\n"
        logBuilder.append(logMessage)
        
        runOnUiThread {
            logTextView.text = logBuilder.toString()
        }
    }
    
    private fun testWebView() {
        log("=== 測試 WebView API 訪問 ===")
        log("模擬 WebView 中的 JavaScript 請求...")
        log("")
        
        Thread {
            try {
                // 測試 1: 檢查服務
                log("測試 1: 檢查服務健康狀態")
                val healthUrl = java.net.URL("http://127.0.0.1:3100/health")
                val healthConn = healthUrl.openConnection() as java.net.HttpURLConnection
                healthConn.requestMethod = "GET"
                healthConn.connectTimeout = 5000
                healthConn.readTimeout = 5000
                
                val healthCode = healthConn.responseCode
                log("  HTTP 狀態碼: $healthCode")
                
                if (healthCode == 200) {
                    val healthResponse = healthConn.inputStream.bufferedReader().readText()
                    log("  ✓ 服務正常")
                    log("  響應: $healthResponse")
                } else {
                    log("  ✗ 服務異常")
                }
                
                healthConn.disconnect()
                log("")
                
                // 測試 2: 測試列印 API
                log("測試 2: 測試列印 API")
                val printUrl = java.net.URL("http://127.0.0.1:3100/print")
                val printConn = printUrl.openConnection() as java.net.HttpURLConnection
                printConn.requestMethod = "POST"
                printConn.setRequestProperty("Content-Type", "application/json")
                printConn.doOutput = true
                printConn.connectTimeout = 5000
                printConn.readTimeout = 5000
                
                val jsonData = """{"command":"^XA^FO50,50^A0N,50,50^FDWebView Test^FS^XZ"}"""
                log("  發送數據: $jsonData")
                
                printConn.outputStream.write(jsonData.toByteArray())
                
                val printCode = printConn.responseCode
                log("  HTTP 狀態碼: $printCode")
                
                if (printCode == 200) {
                    val printResponse = printConn.inputStream.bufferedReader().readText()
                    log("  ✓ API 調用成功")
                    log("  響應: $printResponse")
                    log("")
                    log("如果標籤機列印出 'WebView Test'，")
                    log("說明 WebView 可以正常訪問 API")
                } else {
                    val errorResponse = printConn.errorStream?.bufferedReader()?.readText()
                    log("  ✗ API 調用失敗")
                    log("  錯誤: $errorResponse")
                }
                
                printConn.disconnect()
                log("")
                
                // 測試 3: 測試完整 WMS 標籤
                log("測試 3: 測試完整 WMS 標籤格式")
                val wmsUrl = java.net.URL("http://127.0.0.1:3100/print")
                val wmsConn = wmsUrl.openConnection() as java.net.HttpURLConnection
                wmsConn.requestMethod = "POST"
                wmsConn.setRequestProperty("Content-Type", "application/json")
                wmsConn.doOutput = true
                
                val wmsZpl = """^XA
^CI28
^PW566
^LL350
^FO135,20^A0N,35,35^FDWEBVIEW API TEST^FS
^FO15,85^A0N,35,35^FDINBOUND^FS
^FO150,85^A0N,38,38^FD2026-03-02-^FS
^FO290,75^A0N,48,48^FDWEB001^FS
^XZ"""
                
                val wmsJson = """{"command":"${wmsZpl.replace("\n", "\\n")}"}"""
                log("  發送 WMS 標籤命令")
                
                wmsConn.outputStream.write(wmsJson.toByteArray())
                
                val wmsCode = wmsConn.responseCode
                log("  HTTP 狀態碼: $wmsCode")
                
                if (wmsCode == 200) {
                    val wmsResponse = wmsConn.inputStream.bufferedReader().readText()
                    log("  ✓ WMS 標籤發送成功")
                    log("  響應: $wmsResponse")
                } else {
                    log("  ✗ WMS 標籤發送失敗")
                }
                
                wmsConn.disconnect()
                log("")
                log("=== WebView API 測試完成 ===")
                log("")
                log("結論:")
                log("如果以上測試都成功，說明:")
                log("1. Rust Agent 服務正常運行")
                log("2. API 可以正常訪問")
                log("3. WebView 應該也能正常列印")
                log("")
                log("如果 WebView 還是不能列印，問題可能在:")
                log("1. WMS 前端的 JavaScript 代碼")
                log("2. 請求格式不正確")
                log("3. CORS 或安全策略")
                
            } catch (e: Exception) {
                log("✗ WebView API 測試失敗")
                log("  錯誤: ${e.message}")
                log("  類型: ${e.javaClass.simpleName}")
                e.printStackTrace()
                log("")
                log("可能的原因:")
                log("1. Rust Agent 服務未啟動")
                log("2. 端口 3100 被佔用")
                log("3. 網絡權限問題")
            }
        }.start()
    }
    
    private fun clearLog() {
        logBuilder.clear()
        logTextView.text = "日誌已清除\n"
    }

    /**
     * 顯示 rust_agent_crash.log 的內容（由 PDAApplication 的全域 uncaught
     * exception handler 及 Rust 端的 crash_log 模組寫入）。設計上不需要
     * adb/run-as/root，讓場域裝置在沒有連電腦的情況下也能直接確認閃退紀錄。
     */
    private fun viewCrashLog() {
        log("=== 閃退紀錄 (rust_agent_crash.log) ===")
        try {
            val crashLogFile = File(filesDir, PDAApplication.CRASH_LOG_FILE)
            if (!crashLogFile.exists()) {
                log("目前沒有閃退紀錄")
            } else {
                log(crashLogFile.readText())
            }
        } catch (e: Exception) {
            log("✗ 讀取閃退紀錄失敗: ${e.message}")
        }
        log("=== 閃退紀錄結束 ===")
    }

    private fun clearCrashLog() {
        try {
            val crashLogFile = File(filesDir, PDAApplication.CRASH_LOG_FILE)
            val existed = crashLogFile.exists()
            if (existed) {
                crashLogFile.delete()
            }
            log(if (existed) "閃退紀錄已清除" else "沒有閃退紀錄可清除")
            Toast.makeText(this, "閃退紀錄已清除", Toast.LENGTH_SHORT).show()
        } catch (e: Exception) {
            log("✗ 清除閃退紀錄失敗: ${e.message}")
        }
    }
    
    private fun checkStatus() {
        log("=== 開始檢查系統狀態 ===")
        
        // 1. 檢查藍牙適配器
        val bluetoothAdapter = BluetoothAdapter.getDefaultAdapter()
        if (bluetoothAdapter == null) {
            log("✗ 設備不支持藍牙")
            updateStatus("✗ 設備不支持藍牙")
            return
        }
        log("✓ 藍牙適配器可用")
        
        // 2. 檢查藍牙是否啟用
        if (!bluetoothAdapter.isEnabled) {
            log("✗ 藍牙未啟用")
            updateStatus("✗ 藍牙未啟用，請在設置中啟用")
            return
        }
        log("✓ 藍牙已啟用")
        
        // 3. 列出已配對設備
        try {
            val pairedDevices: Set<BluetoothDevice> = bluetoothAdapter.bondedDevices
            log("已配對設備數量: ${pairedDevices.size}")
            
            if (pairedDevices.isEmpty()) {
                log("⚠ 沒有已配對的設備")
                updateStatus("⚠ 請先在設置中配對標籤機")
            } else {
                log("已配對設備列表:")
                pairedDevices.forEach { device ->
                    log("  - ${device.name ?: "未知"} (${device.address})")
                }
            }
        } catch (e: SecurityException) {
            log("✗ 藍牙權限被拒絕: ${e.message}")
            updateStatus("✗ 需要藍牙權限")
            return
        }
        
        // 4. 檢查配置
        val configManager = ConfigManager(this)
        val config = configManager.loadConfig()
        val configuredMac = config.bluetoothDeviceMac
        
        if (configuredMac.isNullOrEmpty()) {
            log("⚠ config.json 中未配置 MAC 地址")
            updateStatus("⚠ 未配置標籤機 MAC 地址")
        } else {
            log("✓ 配置的 MAC 地址: $configuredMac")
        }
        
        // 5. 檢查 BluetoothPrinterManager 狀態
        val btManager = BluetoothPrinterManager.getInstance()
        val isConnected = btManager.isConnected()
        val currentDevice = btManager.getCurrentDeviceAddress()
        
        log("BluetoothPrinterManager 狀態:")
        log("  - 已連接: $isConnected")
        log("  - 當前設備: ${currentDevice ?: "無"}")
        
        // 6. 更新狀態摘要
        val statusSummary = buildString {
            appendLine("藍牙: ${if (bluetoothAdapter.isEnabled) "✓" else "✗"}")
            appendLine("已配對設備: ${bluetoothAdapter.bondedDevices.size}")
            appendLine("配置 MAC: ${configuredMac ?: "未設置"}")
            appendLine("連接狀態: ${if (isConnected) "✓ 已連接" else "✗ 未連接"}")
        }
        updateStatus(statusSummary)
        
        log("=== 狀態檢查完成 ===")
    }
    
    private fun checkRustService() {
        log("=== 檢查 Rust Agent 服務 ===")
        
        // 檢查服務是否綁定
        val serviceIntent = android.content.Intent(this, com.wms.pda.printAgent.RustAgentService::class.java)
        val isBound = try {
            bindService(serviceIntent, object : android.content.ServiceConnection {
                override fun onServiceConnected(name: android.content.ComponentName?, service: android.os.IBinder?) {
                    log("✓ 服務已綁定")
                    val binder = service as? com.wms.pda.printAgent.RustAgentService.LocalBinder
                    val rustService = binder?.getService()
                    
                    if (rustService != null) {
                        log("✓ 服務實例獲取成功")
                        log("  服務運行狀態: ${rustService.isAgentRunning()}")
                        log("  重啟嘗試次數: ${rustService.getRestartAttempts()}")
                    } else {
                        log("✗ 無法獲取服務實例")
                    }
                    
                    unbindService(this)
                }
                
                override fun onServiceDisconnected(name: android.content.ComponentName?) {
                    log("服務已斷開")
                }
            }, android.content.Context.BIND_AUTO_CREATE)
            true
        } catch (e: Exception) {
            log("✗ 無法綁定服務: ${e.message}")
            false
        }
        
        if (!isBound) {
            log("✗ 服務綁定失敗")
            log("")
            log("可能的原因:")
            log("1. 服務未啟動")
            log("2. 服務崩潰了")
            log("3. 權限問題")
            return
        }
        
        log("")
        log("檢查 Rust 庫是否載入...")
        
        try {
            System.loadLibrary("rust_agent")
            log("✓ Rust 庫可以載入")
        } catch (e: UnsatisfiedLinkError) {
            log("✗ Rust 庫載入失敗")
            log("  錯誤: ${e.message}")
            log("")
            log("這說明 Rust 代碼沒有正確編譯或打包")
            return
        }
        
        log("")
        log("檢查 JNI 方法...")
        
        // 嘗試調用 JNI 方法（不實際啟動服務）
        try {
            // 這裡我們不能直接調用，因為它會阻塞
            log("⚠ JNI 方法存在性無法直接測試")
            log("  需要通過服務日誌確認")
        } catch (e: Exception) {
            log("✗ JNI 方法測試失敗: ${e.message}")
        }
        
        log("")
        log("=== 服務檢查完成 ===")
        log("")
        log("建議:")
        log("1. 查看 Android 系統日誌")
        log("2. 檢查 'RustAgentService' 標籤的日誌")
        log("3. 查找 'Rust' 或 'JNI' 相關錯誤")
    }
    
    private fun testConnection() {
        log("=== 測試藍牙連接 ===")
        
        val configManager = ConfigManager(this)
        val config = configManager.loadConfig()
        val macAddress = config.bluetoothDeviceMac
        
        if (macAddress.isNullOrEmpty()) {
            log("✗ 未配置 MAC 地址")
            log("請在 config.json 中設置 bluetooth_device_mac")
            return
        }
        
        log("嘗試連接到: $macAddress")
        
        Thread {
            try {
                val btManager = BluetoothPrinterManager.getInstance()
                val success = btManager.connect(macAddress)
                
                if (success) {
                    log("✓ 連接成功！")
                    log("設備: $macAddress")
                } else {
                    log("✗ 連接失敗")
                    log("可能原因:")
                    log("  1. MAC 地址不正確")
                    log("  2. 設備未配對")
                    log("  3. 設備未開機或不在範圍內")
                    log("  4. 設備正被其他應用使用")
                }
            } catch (e: Exception) {
                log("✗ 連接異常: ${e.message}")
                e.printStackTrace()
            }
        }.start()
    }
    
    private fun testPrint() {
        log("=== 測試列印 ===")
        
        val btManager = BluetoothPrinterManager.getInstance()
        
        if (!btManager.isConnected()) {
            log("✗ 未連接到標籤機")
            log("請先點擊 '測試連接' 按鈕")
            return
        }
        
        log("使用實際 WMS 標籤格式測試...")
        log("")
        
        Thread {
            try {
                // 使用實際的 WMS 標籤模板，填入測試數據
                val zplCommand = """
^XA
^CI28
^PW566
^LL350
^FX
^FO5,5^GB530,340,3^FS
^FX
^FO135,20^A0N,35,35^FDTEST COMPANY^FS
^FX
^FO5,55^GB530,90,2^FS
^FO15,85^A0N,35,35^FDINBOUND^FS
^FO150,85^A0N,38,38^FD2026-03-02-^FS
^FO290,75^A0N,48,48^FDIN001^FS
^FO440,65^BQN,3,3^FDLA,IB2026030201^FS
^FO15,155^BQN,3,3^FDLA,IV2026030201^FS
^FO160,180^A0N,38,38^FDIV001^FS
^FO275,170^A0N,48,48^FDBOX-01^FS
^FO15,225^A0N,30,30^FDINVOICE TEST^FS
^FX
^FO5,250^GB530,95,2^FS
^FO15,270^A0N,30,30^FDLOCATION^FS
^FO15,300^A0N,38,38^FDA-01-05^FS
^FO440,265^BQN,3,3^FDLA,LOC-A0105^FS
^XZ
                """.trimIndent()
                
                log("ZPL 命令已生成")
                log("標籤尺寸: 566x350")
                log("包含內容:")
                log("  - 公司名稱: TEST COMPANY")
                log("  - 入庫單號: IN001 (2026-03-02)")
                log("  - 發票號碼: IV001 / BOX-01")
                log("  - 儲位: A-01-05")
                log("  - 3 個 QR Code")
                log("")
                log("發送命令到標籤機...")
                
                val success = btManager.writeText(zplCommand)
                
                if (success) {
                    log("✓ 命令發送成功！")
                    log("")
                    log("請檢查標籤機輸出:")
                    log("1. 應該列印一個完整的倉儲標籤")
                    log("2. 包含文字和 3 個 QR Code")
                    log("3. 如果格式正確，說明系統運作正常")
                    log("")
                    log("如果標籤正確列印，你可以:")
                    log("1. 在 Web 前端使用相同格式")
                    log("2. 將 {{變數}} 替換為實際數據")
                    log("3. 通過 API 發送到 localhost:3100/print")
                } else {
                    log("✗ 命令發送失敗")
                    log("連接可能已斷開，請重新測試連接")
                }
                
            } catch (e: Exception) {
                log("✗ 測試異常: ${e.message}")
                e.printStackTrace()
            }
        }.start()
    }
    
    private fun loadConfigToUI() {
        val config = ConfigManager(this).loadConfig()
        macAddressInput.setText(config.bluetoothDeviceMac ?: "")
        wmsUrlInput.setText(config.wmsFrontendUrl)
    }

    private fun isValidMacAddress(mac: String): Boolean {
        return mac.matches(Regex("^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$"))
    }

    private fun isValidUrl(url: String): Boolean {
        return url.startsWith("http://") || url.startsWith("https://")
    }

    private fun saveConfigFromUI() {
        val mac = macAddressInput.text.toString().trim()
        val url = wmsUrlInput.text.toString().trim()

        if (!isValidMacAddress(mac)) {
            macAddressInput.error = "格式錯誤，請輸入 XX:XX:XX:XX:XX:XX"
            return
        }
        if (!isValidUrl(url)) {
            wmsUrlInput.error = "請輸入 http:// 或 https:// 開頭的網址"
            return
        }

        val configManager = ConfigManager(this)
        val updatedConfig = configManager.loadConfig().copy(
            bluetoothDeviceMac = mac,
            wmsFrontendUrl = url
        )
        val success = configManager.saveConfig(updatedConfig)

        if (success) {
            Toast.makeText(this, "設定已儲存", Toast.LENGTH_SHORT).show()
            log("設定已儲存 - MAC: $mac, URL: $url")
        } else {
            Toast.makeText(this, "儲存失敗", Toast.LENGTH_SHORT).show()
            log("設定儲存失敗")
        }
    }

    private fun updateStatus(status: String) {
        runOnUiThread {
            statusTextView.text = status
        }
    }
}
