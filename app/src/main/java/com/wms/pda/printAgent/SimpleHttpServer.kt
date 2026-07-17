package com.wms.pda.printAgent

import android.util.Log
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.PrintWriter
import java.net.ServerSocket
import java.net.Socket
import java.util.UUID
import java.util.concurrent.Executors

/**
 * 簡單的 HTTP 服務器（Kotlin 實現）
 * 作為 Rust Agent 的備用方案
 */
class SimpleHttpServer(private val port: Int = 3100) {
    
    companion object {
        private const val TAG = "SimpleHttpServer"
    }
    
    private var serverSocket: ServerSocket? = null
    private val executor = Executors.newCachedThreadPool()
    @Volatile
    private var isRunning = false
    
    fun start() {
        if (isRunning) {
            Log.w(TAG, "Server is already running")
            return
        }
        
        Thread {
            try {
                serverSocket = ServerSocket(port)
                isRunning = true
                Log.i(TAG, "HTTP Server started on port $port")
                
                while (isRunning) {
                    try {
                        val client = serverSocket?.accept()
                        if (client != null) {
                            executor.execute { handleClient(client) }
                        }
                    } catch (e: Exception) {
                        if (isRunning) {
                            Log.e(TAG, "Error accepting client", e)
                        }
                    }
                }
            } catch (e: Exception) {
                Log.e(TAG, "Server error", e)
            } finally {
                isRunning = false
            }
        }.apply {
            name = "SimpleHttpServer"
            isDaemon = true
            start()
        }
    }
    
    fun stop() {
        isRunning = false
        try {
            serverSocket?.close()
        } catch (e: Exception) {
            Log.e(TAG, "Error closing server", e)
        }
        executor.shutdown()
        Log.i(TAG, "HTTP Server stopped")
    }
    
    private fun handleClient(client: Socket) {
        try {
            val reader = BufferedReader(InputStreamReader(client.getInputStream()))
            val writer = PrintWriter(client.getOutputStream(), true)
            
            // Read request line
            val requestLine = reader.readLine() ?: return
            Log.d(TAG, "Request: $requestLine")
            
            val parts = requestLine.split(" ")
            if (parts.size < 2) return
            
            val method = parts[0]
            val path = parts[1]
            
            // Read headers
            val headers = mutableMapOf<String, String>()
            var line: String?
            while (reader.readLine().also { line = it } != null && line!!.isNotEmpty()) {
                val headerParts = line!!.split(": ", limit = 2)
                if (headerParts.size == 2) {
                    headers[headerParts[0].lowercase()] = headerParts[1]
                }
            }
            
            // Read body if present
            val contentLength = headers["content-length"]?.toIntOrNull() ?: 0
            val body = if (contentLength > 0) {
                val buffer = CharArray(contentLength)
                reader.read(buffer, 0, contentLength)
                String(buffer)
            } else {
                ""
            }
            
            // Handle request
            val response = when {
                method == "GET" && path == "/health" -> handleHealth()
                method == "POST" && path == "/print" -> handlePrint(body)
                else -> createResponse(404, "Not Found")
            }
            
            writer.print(response)
            writer.flush()
            
        } catch (e: Exception) {
            Log.e(TAG, "Error handling client", e)
        } finally {
            try {
                client.close()
            } catch (e: Exception) {
                // Ignore
            }
        }
    }
    
    private fun handleHealth(): String {
        val json = JSONObject().apply {
            put("status", "healthy")
            put("service", "kotlin-print-agent")
            put("timestamp", System.currentTimeMillis() / 1000)
        }
        
        return createResponse(200, "OK", json.toString())
    }
    
    private fun handlePrint(body: String): String {
        try {
            val json = JSONObject(body)
            val command = json.optString("command", "")
            
            if (command.isEmpty()) {
                val errorJson = JSONObject().apply {
                    put("success", false)
                    put("message", "Invalid request: command cannot be empty")
                    put("error_code", "INVALID_REQUEST")
                    put("timestamp", System.currentTimeMillis() / 1000)
                }
                return createResponse(400, "Bad Request", errorJson.toString())
            }
            
            Log.i(TAG, "Print command received, length: ${command.length}")
            
            // Send to Bluetooth
            val btManager = BluetoothPrinterManager.getInstance()
            
            if (!btManager.isConnected()) {
                val errorJson = JSONObject().apply {
                    put("success", false)
                    put("message", "Bluetooth printer not connected")
                    put("error_code", "BT_DISCONNECTED")
                    put("retry_after", 5)
                    put("timestamp", System.currentTimeMillis() / 1000)
                }
                return createResponse(200, "OK", errorJson.toString())
            }
            
            val success = btManager.writeText(command)
            
            val responseJson = if (success) {
                JSONObject().apply {
                    put("success", true)
                    put("message", "Print job sent successfully")
                    put("job_id", UUID.randomUUID().toString())
                    put("timestamp", System.currentTimeMillis() / 1000)
                }
            } else {
                JSONObject().apply {
                    put("success", false)
                    put("message", "Failed to send print command")
                    put("error_code", "BT_SEND_FAILED")
                    put("timestamp", System.currentTimeMillis() / 1000)
                }
            }
            
            return createResponse(200, "OK", responseJson.toString())
            
        } catch (e: Exception) {
            Log.e(TAG, "Error handling print request", e)
            
            val errorJson = JSONObject().apply {
                put("success", false)
                put("message", "Internal server error: ${e.message}")
                put("error_code", "INTERNAL_ERROR")
                put("timestamp", System.currentTimeMillis() / 1000)
            }
            
            return createResponse(500, "Internal Server Error", errorJson.toString())
        }
    }
    
    private fun createResponse(statusCode: Int, statusText: String, body: String = ""): String {
        val response = StringBuilder()
        response.append("HTTP/1.1 $statusCode $statusText\r\n")
        response.append("Content-Type: application/json\r\n")
        response.append("Access-Control-Allow-Origin: *\r\n")
        response.append("Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n")
        response.append("Access-Control-Allow-Headers: Content-Type\r\n")
        response.append("Content-Length: ${body.toByteArray().size}\r\n")
        response.append("Connection: close\r\n")
        response.append("\r\n")
        if (body.isNotEmpty()) {
            response.append(body)
        }
        return response.toString()
    }
}
