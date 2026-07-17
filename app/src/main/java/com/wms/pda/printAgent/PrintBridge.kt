package com.wms.pda.printAgent

import android.util.Log
import android.webkit.JavascriptInterface
import org.json.JSONObject

/**
 * JavaScript Bridge for WebView
 * 允許 WebView 通過 JavaScript 調用原生列印功能
 */
class PrintBridge {
    
    companion object {
        private const val TAG = "PrintBridge"
    }
    
    /**
     * 列印標籤
     * 從 JavaScript 調用：window.AndroidPrint.print(zplCommand)
     */
    @JavascriptInterface
    fun print(command: String): String {
        Log.i(TAG, "Print called from JavaScript, command length: ${command.length}")
        
        return try {
            val btManager = BluetoothPrinterManager.getInstance()
            
            if (!btManager.isConnected()) {
                Log.w(TAG, "Bluetooth not connected")
                createErrorResponse("Bluetooth printer not connected", "BT_DISCONNECTED")
            } else {
                val success = btManager.writeText(command)
                
                if (success) {
                    Log.i(TAG, "Print command sent successfully")
                    createSuccessResponse()
                } else {
                    Log.e(TAG, "Failed to send print command")
                    createErrorResponse("Failed to send print command", "BT_SEND_FAILED")
                }
            }
        } catch (e: Exception) {
            Log.e(TAG, "Print error", e)
            createErrorResponse("Print error: ${e.message}", "INTERNAL_ERROR")
        }
    }
    
    /**
     * 檢查藍牙連接狀態
     * 從 JavaScript 調用：window.AndroidPrint.isConnected()
     */
    @JavascriptInterface
    fun isConnected(): Boolean {
        val connected = BluetoothPrinterManager.getInstance().isConnected()
        Log.d(TAG, "isConnected called from JavaScript: $connected")
        return connected
    }
    
    /**
     * 獲取當前設備地址
     * 從 JavaScript 調用：window.AndroidPrint.getDeviceAddress()
     */
    @JavascriptInterface
    fun getDeviceAddress(): String {
        val address = BluetoothPrinterManager.getInstance().getCurrentDeviceAddress() ?: ""
        Log.d(TAG, "getDeviceAddress called from JavaScript: $address")
        return address
    }
    
    private fun createSuccessResponse(): String {
        return JSONObject().apply {
            put("success", true)
            put("message", "Print job sent successfully")
            put("timestamp", System.currentTimeMillis() / 1000)
        }.toString()
    }
    
    private fun createErrorResponse(message: String, errorCode: String): String {
        return JSONObject().apply {
            put("success", false)
            put("message", message)
            put("error_code", errorCode)
            put("timestamp", System.currentTimeMillis() / 1000)
        }.toString()
    }
}
