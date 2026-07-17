package com.wms.pda.printAgent

import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothSocket
import android.util.Log
import java.io.IOException
import java.io.OutputStream
import java.util.UUID

/**
 * BluetoothPrinterManager - 管理藍牙標籤機連接和通信
 * 提供給 Rust Agent 通過 JNI 調用
 */
class BluetoothPrinterManager {
    
    companion object {
        private const val TAG = "BluetoothPrinterMgr"
        
        // SPP UUID for Serial Port Profile
        private val SPP_UUID: UUID = UUID.fromString("00001101-0000-1000-8000-00805F9B34FB")
        
        // Singleton instance
        @Volatile
        private var instance: BluetoothPrinterManager? = null
        
        fun getInstance(): BluetoothPrinterManager {
            return instance ?: synchronized(this) {
                instance ?: BluetoothPrinterManager().also { instance = it }
            }
        }
    }
    
    private var bluetoothAdapter: BluetoothAdapter? = null
    private var bluetoothSocket: BluetoothSocket? = null
    private var outputStream: OutputStream? = null
    private var currentDeviceAddress: String? = null
    
    init {
        try {
            bluetoothAdapter = BluetoothAdapter.getDefaultAdapter()
            if (bluetoothAdapter == null) {
                Log.e(TAG, "Bluetooth adapter not available on this device")
            } else {
                Log.i(TAG, "Bluetooth adapter initialized")
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to initialize Bluetooth adapter", e)
        }
    }
    
    /**
     * 連接到藍牙設備
     * @param deviceAddress 藍牙設備 MAC 地址 (格式: XX:XX:XX:XX:XX:XX)
     * @return 連接是否成功
     */
    @Synchronized
    fun connect(deviceAddress: String): Boolean {
        Log.i(TAG, "Attempting to connect to device: $deviceAddress")
        
        // 如果已經連接到相同設備，直接返回成功
        if (isConnected() && currentDeviceAddress == deviceAddress) {
            Log.i(TAG, "Already connected to $deviceAddress")
            return true
        }
        
        // 斷開現有連接
        disconnect()
        
        try {
            val adapter = bluetoothAdapter ?: run {
                Log.e(TAG, "Bluetooth adapter not available")
                return false
            }
            
            if (!adapter.isEnabled) {
                Log.e(TAG, "Bluetooth is not enabled")
                return false
            }
            
            // 驗證 MAC 地址格式
            if (!isValidMacAddress(deviceAddress)) {
                Log.e(TAG, "Invalid MAC address format: $deviceAddress")
                return false
            }
            
            // 獲取遠程設備
            val device: BluetoothDevice = try {
                adapter.getRemoteDevice(deviceAddress)
            } catch (e: IllegalArgumentException) {
                Log.e(TAG, "Invalid Bluetooth address: $deviceAddress", e)
                return false
            }
            
            Log.d(TAG, "Remote device obtained: ${device.name ?: "Unknown"}")
            
            // 創建 RFCOMM socket
            bluetoothSocket = try {
                device.createRfcommSocketToServiceRecord(SPP_UUID)
            } catch (e: IOException) {
                Log.e(TAG, "Failed to create RFCOMM socket", e)
                return false
            }
            
            // 取消設備發現以提高連接速度
            if (adapter.isDiscovering) {
                adapter.cancelDiscovery()
            }
            
            // 連接 socket
            try {
                bluetoothSocket?.connect()
                Log.i(TAG, "Socket connected successfully")
            } catch (e: IOException) {
                Log.e(TAG, "Failed to connect socket", e)
                try {
                    bluetoothSocket?.close()
                } catch (closeException: IOException) {
                    Log.e(TAG, "Failed to close socket after connection failure", closeException)
                }
                bluetoothSocket = null
                return false
            }
            
            // 獲取輸出流
            outputStream = try {
                bluetoothSocket?.outputStream
            } catch (e: IOException) {
                Log.e(TAG, "Failed to get output stream", e)
                disconnect()
                return false
            }
            
            currentDeviceAddress = deviceAddress
            Log.i(TAG, "Successfully connected to $deviceAddress")
            return true
            
        } catch (e: Exception) {
            Log.e(TAG, "Unexpected error during connection", e)
            disconnect()
            return false
        }
    }
    
    /**
     * 斷開藍牙連接
     */
    @Synchronized
    fun disconnect() {
        Log.i(TAG, "Disconnecting from Bluetooth device")
        
        try {
            outputStream?.close()
        } catch (e: IOException) {
            Log.e(TAG, "Error closing output stream", e)
        } finally {
            outputStream = null
        }
        
        try {
            bluetoothSocket?.close()
        } catch (e: IOException) {
            Log.e(TAG, "Error closing socket", e)
        } finally {
            bluetoothSocket = null
        }
        
        currentDeviceAddress = null
        Log.i(TAG, "Disconnected")
    }
    
    /**
     * 檢查是否已連接
     */
    @Synchronized
    fun isConnected(): Boolean {
        return bluetoothSocket?.isConnected == true && outputStream != null
    }
    
    /**
     * 發送數據到藍牙設備
     * @param data 要發送的數據
     * @return 發送是否成功
     */
    @Synchronized
    fun write(data: ByteArray): Boolean {
        if (!isConnected()) {
            Log.e(TAG, "Cannot write: not connected")
            return false
        }
        
        if (data.isEmpty()) {
            Log.w(TAG, "Cannot write: empty data")
            return false
        }
        
        try {
            Log.d(TAG, "Writing ${data.size} bytes to Bluetooth device")
            outputStream?.write(data)
            outputStream?.flush()
            Log.i(TAG, "Successfully wrote ${data.size} bytes")
            return true
        } catch (e: IOException) {
            Log.e(TAG, "Failed to write data", e)
            // 連接可能已斷開，清理狀態
            disconnect()
            return false
        }
    }
    
    /**
     * 發送字符串到藍牙設備
     * @param text 要發送的文本
     * @return 發送是否成功
     */
    fun writeText(text: String): Boolean {
        return write(text.toByteArray(Charsets.UTF_8))
    }
    
    /**
     * 獲取當前連接的設備地址
     */
    fun getCurrentDeviceAddress(): String? {
        return currentDeviceAddress
    }
    
    /**
     * 驗證 MAC 地址格式
     */
    private fun isValidMacAddress(address: String): Boolean {
        if (address.length != 17) return false
        
        val parts = address.split(":")
        if (parts.size != 6) return false
        
        return parts.all { part ->
            part.length == 2 && part.all { it.isDigit() || it.uppercaseChar() in 'A'..'F' }
        }
    }
    
    /**
     * 檢查藍牙是否可用
     */
    fun isBluetoothAvailable(): Boolean {
        return bluetoothAdapter != null
    }
    
    /**
     * 檢查藍牙是否已啟用
     */
    fun isBluetoothEnabled(): Boolean {
        return bluetoothAdapter?.isEnabled == true
    }
}
