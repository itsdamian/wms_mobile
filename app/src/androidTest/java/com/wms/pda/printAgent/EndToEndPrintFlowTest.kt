package com.wms.pda.printAgent

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.OutputStreamWriter
import java.net.HttpURLConnection
import java.net.URL
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

/**
 * Integration tests for end-to-end print flow
 * Tests the complete flow from HTTP request to Bluetooth transmission (simulated)
 * Requirements: 3.3, 3.4, 6.7
 */
@RunWith(AndroidJUnit4::class)
class EndToEndPrintFlowTest {
    
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val rustAgentUrl = "http://127.0.0.1:3100"
    
    @Before
    fun setup() {
        // Wait for Rust agent to be ready
        Thread.sleep(2000)
    }
    
    /**
     * Test: Health check endpoint is accessible
     * Requirement: 2.1
     */
    @Test
    fun testHealthCheckEndpoint() {
        val url = URL("$rustAgentUrl/health")
        val connection = url.openConnection() as HttpURLConnection
        
        try {
            connection.requestMethod = "GET"
            connection.connectTimeout = 5000
            connection.readTimeout = 5000
            
            val responseCode = connection.responseCode
            assertEquals(200, responseCode, "Health check should return 200 OK")
            
            val response = BufferedReader(InputStreamReader(connection.inputStream)).use {
                it.readText()
            }
            
            assertTrue(response.contains("healthy"), "Response should contain 'healthy'")
            assertTrue(response.contains("rust-print-agent"), "Response should contain service name")
        } finally {
            connection.disconnect()
        }
    }
    
    /**
     * Test: Print request with valid command
     * Requirement: 6.1, 6.2, 6.3
     */
    @Test
    fun testPrintRequestWithValidCommand() {
        val url = URL("$rustAgentUrl/print")
        val connection = url.openConnection() as HttpURLConnection
        
        try {
            connection.requestMethod = "POST"
            connection.setRequestProperty("Content-Type", "application/json")
            connection.doOutput = true
            connection.connectTimeout = 5000
            connection.readTimeout = 5000
            
            val jsonPayload = """
                {
                    "command": "^XA^FO50,50^ADN,36,20^FDTest Label^FS^XZ"
                }
            """.trimIndent()
            
            OutputStreamWriter(connection.outputStream).use {
                it.write(jsonPayload)
                it.flush()
            }
            
            val responseCode = connection.responseCode
            assertEquals(200, responseCode, "Print request should return 200 OK")
            
            val response = BufferedReader(InputStreamReader(connection.inputStream)).use {
                it.readText()
            }
            
            assertTrue(response.contains("timestamp"), "Response should contain timestamp")
            assertTrue(response.contains("message"), "Response should contain message")
        } finally {
            connection.disconnect()
        }
    }
    
    /**
     * Test: Print request with empty command returns error
     * Requirement: 6.6
     */
    @Test
    fun testPrintRequestWithEmptyCommand() {
        val url = URL("$rustAgentUrl/print")
        val connection = url.openConnection() as HttpURLConnection
        
        try {
            connection.requestMethod = "POST"
            connection.setRequestProperty("Content-Type", "application/json")
            connection.doOutput = true
            connection.connectTimeout = 5000
            connection.readTimeout = 5000
            
            val jsonPayload = """
                {
                    "command": ""
                }
            """.trimIndent()
            
            OutputStreamWriter(connection.outputStream).use {
                it.write(jsonPayload)
                it.flush()
            }
            
            val responseCode = connection.responseCode
            assertEquals(400, responseCode, "Empty command should return 400 Bad Request")
            
            val response = BufferedReader(InputStreamReader(connection.errorStream)).use {
                it.readText()
            }
            
            assertTrue(response.contains("error_code"), "Error response should contain error_code")
            assertTrue(response.contains("INVALID_REQUEST"), "Error code should be INVALID_REQUEST")
        } finally {
            connection.disconnect()
        }
    }
    
    /**
     * Test: Multiple sequential print requests
     * Requirement: 6.7
     */
    @Test
    fun testMultipleSequentialPrintRequests() {
        val url = URL("$rustAgentUrl/print")
        
        for (i in 1..5) {
            val connection = url.openConnection() as HttpURLConnection
            
            try {
                connection.requestMethod = "POST"
                connection.setRequestProperty("Content-Type", "application/json")
                connection.doOutput = true
                connection.connectTimeout = 5000
                connection.readTimeout = 5000
                
                val jsonPayload = """
                    {
                        "command": "^XA^FO50,50^FDLabel $i^FS^XZ"
                    }
                """.trimIndent()
                
                OutputStreamWriter(connection.outputStream).use {
                    it.write(jsonPayload)
                    it.flush()
                }
                
                val responseCode = connection.responseCode
                assertEquals(200, responseCode, "Request $i should return 200 OK")
                
                val response = BufferedReader(InputStreamReader(connection.inputStream)).use {
                    it.readText()
                }
                
                assertTrue(response.contains("timestamp"), "Response $i should contain timestamp")
            } finally {
                connection.disconnect()
            }
            
            // Small delay between requests
            Thread.sleep(100)
        }
    }
    
    /**
     * Test: Print request response format
     * Requirement: 6.3, 6.4
     */
    @Test
    fun testPrintResponseFormat() {
        val url = URL("$rustAgentUrl/print")
        val connection = url.openConnection() as HttpURLConnection
        
        try {
            connection.requestMethod = "POST"
            connection.setRequestProperty("Content-Type", "application/json")
            connection.doOutput = true
            connection.connectTimeout = 5000
            connection.readTimeout = 5000
            
            val jsonPayload = """
                {
                    "command": "^XA^FO50,50^FDTest^FS^XZ"
                }
            """.trimIndent()
            
            OutputStreamWriter(connection.outputStream).use {
                it.write(jsonPayload)
                it.flush()
            }
            
            val response = BufferedReader(InputStreamReader(connection.inputStream)).use {
                it.readText()
            }
            
            // Verify response contains required fields
            assertTrue(response.contains("\"success\""), "Response should contain success field")
            assertTrue(response.contains("\"message\""), "Response should contain message field")
            assertTrue(response.contains("\"timestamp\""), "Response should contain timestamp field")
            
            // Response should contain either job_id (success) or error_code (failure)
            val hasJobId = response.contains("\"job_id\"")
            val hasErrorCode = response.contains("\"error_code\"")
            assertTrue(hasJobId || hasErrorCode, "Response should contain job_id or error_code")
        } finally {
            connection.disconnect()
        }
    }
}
