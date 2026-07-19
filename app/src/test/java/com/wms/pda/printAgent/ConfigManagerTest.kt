package com.wms.pda.printAgent

import android.content.Context
import android.content.res.AssetManager
import org.junit.After
import org.junit.Assert.*
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.mockito.Mock
import org.mockito.Mockito.*
import org.mockito.MockitoAnnotations
import org.robolectric.RobolectricTestRunner
import java.io.File
import java.io.IOException

/**
 * Unit tests for ConfigManager
 * Requirements: 3.1, 7.1
 *
 * Runs under Robolectric (not a plain Mockito runner) because ConfigManager
 * calls android.util.Log, which throws "not mocked" without a shadow.
 */
@RunWith(RobolectricTestRunner::class)
class ConfigManagerTest {

    @Mock
    private lateinit var mockContext: Context

    private lateinit var configManager: ConfigManager
    private lateinit var testConfigFile: File
    private lateinit var testFilesDir: File

    @Before
    fun setup() {
        MockitoAnnotations.openMocks(this)

        // Create a temporary directory for test files
        testFilesDir = createTempDir("config_test")
        testConfigFile = File(testFilesDir, "config.json")

        // Mock context to return our test directory
        `when`(mockContext.filesDir).thenReturn(testFilesDir)

        // No bundled asset in this mock context - simulates the "copy from
        // assets failed" path so ConfigManager falls back to in-code defaults.
        val mockAssets = mock(AssetManager::class.java)
        `when`(mockAssets.open(anyString())).thenThrow(IOException("no asset in test context"))
        `when`(mockContext.assets).thenReturn(mockAssets)

        configManager = ConfigManager(mockContext)
    }
    
    @After
    fun tearDown() {
        // Clean up test files
        testFilesDir.deleteRecursively()
    }
    
    @Test
    fun testLoadConfig_DefaultValues() {
        // When config file doesn't exist, should return defaults
        val config = configManager.loadConfig()
        
        assertEquals("https://wms.example.com", config.wmsFrontendUrl)
        assertEquals(3100, config.rustAgentPort)
        assertNull(config.bluetoothDeviceMac)
        assertTrue(config.autoReconnect)
        assertEquals(5, config.maxReconnectAttempts)
        assertEquals("info", config.logLevel)
        assertEquals(3L, config.requestTimeoutSecs)
    }
    
    @Test
    fun testLoadConfig_CreatesDefaultFile() {
        // Loading config when file doesn't exist should create it
        assertFalse(testConfigFile.exists())
        
        configManager.loadConfig()
        
        assertTrue(testConfigFile.exists())
    }
    
    @Test
    fun testSaveConfig_Success() {
        val config = ConfigManager.Config(
            wmsFrontendUrl = "https://test.example.com",
            rustAgentPort = 4000,
            bluetoothDeviceMac = "00:11:22:33:44:55",
            autoReconnect = false,
            maxReconnectAttempts = 3,
            logLevel = "debug",
            requestTimeoutSecs = 5L
        )
        
        val result = configManager.saveConfig(config)
        
        assertTrue(result)
        assertTrue(testConfigFile.exists())
    }
    
    @Test
    fun testSaveAndLoadConfig_RoundTrip() {
        val originalConfig = ConfigManager.Config(
            wmsFrontendUrl = "https://test.example.com",
            rustAgentPort = 4000,
            bluetoothDeviceMac = "AA:BB:CC:DD:EE:FF",
            autoReconnect = false,
            maxReconnectAttempts = 10,
            logLevel = "debug",
            requestTimeoutSecs = 10L
        )
        
        configManager.saveConfig(originalConfig)
        val loadedConfig = configManager.loadConfig()
        
        assertEquals(originalConfig.wmsFrontendUrl, loadedConfig.wmsFrontendUrl)
        assertEquals(originalConfig.rustAgentPort, loadedConfig.rustAgentPort)
        assertEquals(originalConfig.bluetoothDeviceMac, loadedConfig.bluetoothDeviceMac)
        assertEquals(originalConfig.autoReconnect, loadedConfig.autoReconnect)
        assertEquals(originalConfig.maxReconnectAttempts, loadedConfig.maxReconnectAttempts)
        assertEquals(originalConfig.logLevel, loadedConfig.logLevel)
        assertEquals(originalConfig.requestTimeoutSecs, loadedConfig.requestTimeoutSecs)
    }
    
    @Test
    fun testLoadConfig_WithNullBluetoothMac() {
        val config = ConfigManager.Config(
            bluetoothDeviceMac = null
        )
        
        configManager.saveConfig(config)
        val loadedConfig = configManager.loadConfig()
        
        assertNull(loadedConfig.bluetoothDeviceMac)
    }
    
    @Test
    fun testUpdateBluetoothMac_Success() {
        val mac = "11:22:33:44:55:66"
        
        val result = configManager.updateBluetoothMac(mac)
        
        assertTrue(result)
        
        val loadedConfig = configManager.loadConfig()
        assertEquals(mac, loadedConfig.bluetoothDeviceMac)
    }
    
    @Test
    fun testUpdateBluetoothMac_UpdatesExistingConfig() {
        // Save initial config
        val initialConfig = ConfigManager.Config(
            wmsFrontendUrl = "https://test.com",
            rustAgentPort = 5000
        )
        configManager.saveConfig(initialConfig)
        
        // Update Bluetooth MAC
        val newMac = "AA:BB:CC:DD:EE:FF"
        configManager.updateBluetoothMac(newMac)
        
        // Verify other fields are preserved
        val loadedConfig = configManager.loadConfig()
        assertEquals("https://test.com", loadedConfig.wmsFrontendUrl)
        assertEquals(5000, loadedConfig.rustAgentPort)
        assertEquals(newMac, loadedConfig.bluetoothDeviceMac)
    }
    
    @Test
    fun testGetConfigFilePath() {
        val path = configManager.getConfigFilePath()
        
        assertTrue(path.endsWith("config.json"))
        assertTrue(path.contains(testFilesDir.absolutePath))
    }
    
    @Test
    fun testConfigExists_WhenFileDoesNotExist() {
        assertFalse(configManager.configExists())
    }
    
    @Test
    fun testConfigExists_WhenFileExists() {
        configManager.saveConfig(ConfigManager.Config())
        
        assertTrue(configManager.configExists())
    }
    
    @Test
    fun testDeleteConfig_Success() {
        // Create config file
        configManager.saveConfig(ConfigManager.Config())
        assertTrue(testConfigFile.exists())
        
        // Delete it
        val result = configManager.deleteConfig()
        
        assertTrue(result)
        assertFalse(testConfigFile.exists())
    }
    
    @Test
    fun testDeleteConfig_WhenFileDoesNotExist() {
        assertFalse(testConfigFile.exists())
        
        // Should still return true
        val result = configManager.deleteConfig()
        
        assertTrue(result)
    }
    
    @Test
    fun testLoadConfig_InvalidJson() {
        // Write invalid JSON to file
        testConfigFile.writeText("{ invalid json }")
        
        // Should return default config
        val config = configManager.loadConfig()
        
        assertEquals("https://wms.example.com", config.wmsFrontendUrl)
    }
    
    @Test
    fun testLoadConfig_PartialJson() {
        // Write partial JSON (missing some fields)
        testConfigFile.writeText("""
            {
                "wms_frontend_url": "https://partial.com",
                "rust_agent_port": 8080
            }
        """.trimIndent())
        
        val config = configManager.loadConfig()
        
        // Should load provided fields
        assertEquals("https://partial.com", config.wmsFrontendUrl)
        assertEquals(8080, config.rustAgentPort)
        
        // Should use defaults for missing fields
        assertNull(config.bluetoothDeviceMac)
        assertTrue(config.autoReconnect)
        assertEquals(5, config.maxReconnectAttempts)
    }
    
    @Test
    fun testConfig_DataClass_Copy() {
        val original = ConfigManager.Config(
            wmsFrontendUrl = "https://original.com",
            rustAgentPort = 3000
        )
        
        val modified = original.copy(rustAgentPort = 4000)
        
        assertEquals("https://original.com", modified.wmsFrontendUrl)
        assertEquals(4000, modified.rustAgentPort)
        assertEquals(original.bluetoothDeviceMac, modified.bluetoothDeviceMac)
    }
    
    @Test
    fun testConfig_DataClass_Equality() {
        val config1 = ConfigManager.Config(
            wmsFrontendUrl = "https://test.com",
            rustAgentPort = 3100
        )
        
        val config2 = ConfigManager.Config(
            wmsFrontendUrl = "https://test.com",
            rustAgentPort = 3100
        )
        
        assertEquals(config1, config2)
    }
    
    @Test
    fun testSaveConfig_WithSpecialCharacters() {
        val config = ConfigManager.Config(
            wmsFrontendUrl = "https://test.com/path?query=value&other=123"
        )
        
        configManager.saveConfig(config)
        val loadedConfig = configManager.loadConfig()
        
        assertEquals(config.wmsFrontendUrl, loadedConfig.wmsFrontendUrl)
    }
    
    @Test
    fun testSaveConfig_WithUnicodeCharacters() {
        val config = ConfigManager.Config(
            wmsFrontendUrl = "https://測試.com"
        )
        
        configManager.saveConfig(config)
        val loadedConfig = configManager.loadConfig()
        
        assertEquals(config.wmsFrontendUrl, loadedConfig.wmsFrontendUrl)
    }
}
