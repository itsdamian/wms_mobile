package com.wms.pda.printAgent

import android.util.Log

/**
 * BluetoothJniBridge - JNI 橋接層
 * 提供給 Rust 代碼調用的靜態方法
 */
object BluetoothJniBridge {
    
    private const val TAG = "BluetoothJniBridge"
    
    /**
     * 連接到藍牙設備
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun connect(deviceAddress: String): Boolean {
        Log.d(TAG, "JNI: connect($deviceAddress)")
        return try {
            BluetoothPrinterManager.getInstance().connect(deviceAddress)
        } catch (e: Exception) {
            Log.e(TAG, "JNI: connect failed", e)
            false
        }
    }
    
    /**
     * 斷開藍牙連接
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun disconnect() {
        Log.d(TAG, "JNI: disconnect()")
        try {
            BluetoothPrinterManager.getInstance().disconnect()
        } catch (e: Exception) {
            Log.e(TAG, "JNI: disconnect failed", e)
        }
    }
    
    /**
     * 檢查是否已連接
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun isConnected(): Boolean {
        return try {
            BluetoothPrinterManager.getInstance().isConnected()
        } catch (e: Exception) {
            Log.e(TAG, "JNI: isConnected failed", e)
            false
        }
    }
    
    /**
     * 發送數據到藍牙設備
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun write(data: ByteArray): Boolean {
        Log.d(TAG, "JNI: write(${data.size} bytes)")
        return try {
            BluetoothPrinterManager.getInstance().write(data)
        } catch (e: Exception) {
            Log.e(TAG, "JNI: write failed", e)
            false
        }
    }
    
    /**
     * 發送文本到藍牙設備
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun writeText(text: String): Boolean {
        Log.d(TAG, "JNI: writeText(${text.length} chars)")
        return try {
            BluetoothPrinterManager.getInstance().writeText(text)
        } catch (e: Exception) {
            Log.e(TAG, "JNI: writeText failed", e)
            false
        }
    }
    
    /**
     * 獲取當前連接的設備地址
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun getCurrentDeviceAddress(): String? {
        return try {
            BluetoothPrinterManager.getInstance().getCurrentDeviceAddress()
        } catch (e: Exception) {
            Log.e(TAG, "JNI: getCurrentDeviceAddress failed", e)
            null
        }
    }
    
    /**
     * 檢查藍牙是否可用
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun isBluetoothAvailable(): Boolean {
        return try {
            BluetoothPrinterManager.getInstance().isBluetoothAvailable()
        } catch (e: Exception) {
            Log.e(TAG, "JNI: isBluetoothAvailable failed", e)
            false
        }
    }
    
    /**
     * 檢查藍牙是否已啟用
     * 從 Rust 通過 JNI 調用
     */
    @JvmStatic
    fun isBluetoothEnabled(): Boolean {
        return try {
            BluetoothPrinterManager.getInstance().isBluetoothEnabled()
        } catch (e: Exception) {
            Log.e(TAG, "JNI: isBluetoothEnabled failed", e)
            false
        }
    }
}
