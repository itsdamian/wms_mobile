package com.wms.pda.printAgent

import android.content.Context
import android.util.Log
import org.json.JSONException
import org.json.JSONObject
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException

/**
 * ConfigManager - Manages application configuration
 * Handles reading and writing config.json file
 * Requirements: 3.1, 7.1
 */
class ConfigManager(private val context: Context) {
    
    companion object {
        private const val TAG = "ConfigManager"
        private const val CONFIG_FILE_NAME = "config.json"
        
        // Default configuration values
        private const val DEFAULT_WMS_URL = "https://wms.example.com"
        private const val DEFAULT_RUST_PORT = 3100
        private const val DEFAULT_AUTO_RECONNECT = true
        private const val DEFAULT_MAX_RECONNECT_ATTEMPTS = 5
        private const val DEFAULT_LOG_LEVEL = "info"
        private const val DEFAULT_REQUEST_TIMEOUT = 3L
    }
    
    /**
     * Configuration data class
     */
    data class Config(
        val wmsFrontendUrl: String = DEFAULT_WMS_URL,
        val rustAgentPort: Int = DEFAULT_RUST_PORT,
        val bluetoothDeviceMac: String? = null,
        val autoReconnect: Boolean = DEFAULT_AUTO_RECONNECT,
        val maxReconnectAttempts: Int = DEFAULT_MAX_RECONNECT_ATTEMPTS,
        val logLevel: String = DEFAULT_LOG_LEVEL,
        val requestTimeoutSecs: Long = DEFAULT_REQUEST_TIMEOUT
    )
    
    private val configFile: File = File(context.filesDir, CONFIG_FILE_NAME)
    
    /**
     * Loads configuration from file
     * Returns default config if file doesn't exist or is invalid
     */
    fun loadConfig(): Config {
        return try {
            if (!configFile.exists()) {
                Log.i(TAG, "Config file not found, attempting to copy from assets")
                copyConfigFromAssets()
            }
            
            val jsonString = FileInputStream(configFile).bufferedReader().use { it.readText() }
            val jsonObject = JSONObject(jsonString)
            
            val config = Config(
                wmsFrontendUrl = jsonObject.optString("wms_frontend_url", DEFAULT_WMS_URL),
                rustAgentPort = jsonObject.optInt("rust_agent_port", DEFAULT_RUST_PORT),
                bluetoothDeviceMac = if (jsonObject.has("bluetooth_device_mac")) {
                    jsonObject.getString("bluetooth_device_mac")
                } else {
                    null
                },
                autoReconnect = jsonObject.optBoolean("auto_reconnect", DEFAULT_AUTO_RECONNECT),
                maxReconnectAttempts = jsonObject.optInt("max_reconnect_attempts", DEFAULT_MAX_RECONNECT_ATTEMPTS),
                logLevel = jsonObject.optString("log_level", DEFAULT_LOG_LEVEL),
                requestTimeoutSecs = jsonObject.optLong("request_timeout_secs", DEFAULT_REQUEST_TIMEOUT)
            )
            
            Log.i(TAG, "Config loaded successfully: $config")
            config
            
        } catch (e: IOException) {
            Log.e(TAG, "Failed to read config file", e)
            Config()
        } catch (e: JSONException) {
            Log.e(TAG, "Failed to parse config JSON", e)
            Config()
        }
    }
    
    /**
     * Saves configuration to file
     */
    fun saveConfig(config: Config): Boolean {
        return try {
            val jsonObject = JSONObject().apply {
                put("wms_frontend_url", config.wmsFrontendUrl)
                put("rust_agent_port", config.rustAgentPort)
                if (config.bluetoothDeviceMac != null) {
                    put("bluetooth_device_mac", config.bluetoothDeviceMac)
                }
                put("auto_reconnect", config.autoReconnect)
                put("max_reconnect_attempts", config.maxReconnectAttempts)
                put("log_level", config.logLevel)
                put("request_timeout_secs", config.requestTimeoutSecs)
            }
            
            FileOutputStream(configFile).use { output ->
                output.write(jsonObject.toString(2).toByteArray())
            }
            
            Log.i(TAG, "Config saved successfully")
            true
            
        } catch (e: IOException) {
            Log.e(TAG, "Failed to write config file", e)
            false
        } catch (e: JSONException) {
            Log.e(TAG, "Failed to create config JSON", e)
            false
        }
    }
    
    /**
     * Updates the Bluetooth device MAC address
     */
    fun updateBluetoothMac(mac: String): Boolean {
        val currentConfig = loadConfig()
        val updatedConfig = currentConfig.copy(bluetoothDeviceMac = mac)
        return saveConfig(updatedConfig)
    }
    
    /**
     * Gets the config file path for Rust agent
     */
    fun getConfigFilePath(): String {
        return configFile.absolutePath
    }
    
    /**
     * Checks if config file exists
     */
    fun configExists(): Boolean {
        return configFile.exists()
    }
    
    /**
     * Deletes the config file
     */
    fun deleteConfig(): Boolean {
        return try {
            if (configFile.exists()) {
                configFile.delete()
            } else {
                true
            }
        } catch (e: Exception) {
            Log.e(TAG, "Failed to delete config file", e)
            false
        }
    }
    
    /**
     * Copies default config from assets to files directory
     */
    private fun copyConfigFromAssets() {
        try {
            context.assets.open(CONFIG_FILE_NAME).use { input ->
                FileOutputStream(configFile).use { output ->
                    input.copyTo(output)
                }
            }
            Log.i(TAG, "Config copied from assets successfully")
        } catch (e: IOException) {
            Log.w(TAG, "Failed to copy config from assets, creating default config", e)
            val defaultConfig = Config()
            saveConfig(defaultConfig)
        }
    }
}
