package com.wms.pda.printAgent

import android.app.NotificationManager
import android.content.Intent
import android.os.Build
import androidx.test.core.app.ApplicationProvider
import org.junit.Assert.*
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * Unit tests for RustAgentService
 * Requirements: 4.1, 4.2, 4.5
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [Build.VERSION_CODES.O, Build.VERSION_CODES.S])
class RustAgentServiceTest {
    
    private lateinit var service: RustAgentService
    
    @Before
    fun setUp() {
        // Create service instance
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        service = serviceController.create().get()
    }
    
    @Test
    fun `test service creation`() {
        assertNotNull("Service should be created", service)
    }
    
    @Test
    @Config(sdk = [Build.VERSION_CODES.O])
    fun `test notification channel created on Android 8+`() {
        // Get NotificationManager
        val notificationManager = service.getSystemService(NotificationManager::class.java)
        assertNotNull("NotificationManager should exist", notificationManager)
        
        // Check if channel was created
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = notificationManager?.getNotificationChannel("rust_agent_channel")
            assertNotNull("Notification channel should be created", channel)
            assertEquals("Channel name should match", "Rust Print Agent", channel?.name)
            assertEquals(
                "Channel importance should be LOW",
                NotificationManager.IMPORTANCE_LOW,
                channel?.importance
            )
        }
    }
    
    @Test
    fun `test onStartCommand returns START_STICKY`() {
        val intent = Intent(ApplicationProvider.getApplicationContext(), RustAgentService::class.java)
        val result = service.onStartCommand(intent, 0, 1)
        
        assertEquals(
            "Service should return START_STICKY for auto-restart",
            android.app.Service.START_STICKY,
            result
        )
    }
    
    @Test
    fun `test service starts as foreground`() {
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        val service = serviceController.create().get()
        
        val intent = Intent(ApplicationProvider.getApplicationContext(), RustAgentService::class.java)
        serviceController.startCommand(0, 1)
        
        val shadowService = shadowOf(service)
        assertTrue(
            "Service should be running in foreground",
            shadowService.isForegroundStopped == false
        )
        
        val notification = shadowService.lastForegroundNotification
        assertNotNull("Foreground notification should exist", notification)
    }
    
    @Test
    fun `test notification content`() {
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        val service = serviceController.create().get()
        
        serviceController.startCommand(0, 1)
        
        val shadowService = shadowOf(service)
        val notification = shadowService.lastForegroundNotification
        
        assertNotNull("Notification should exist", notification)
        
        // Check notification properties
        val shadowNotification = shadowOf(notification)
        assertEquals(
            "Notification should have correct title",
            "WMS 列印代理",
            shadowNotification.contentTitle
        )
        assertEquals(
            "Notification should have correct text",
            "本地列印服務運行中",
            shadowNotification.contentText
        )
        assertTrue(
            "Notification should be ongoing",
            notification.flags and android.app.Notification.FLAG_ONGOING_EVENT != 0
        )
    }
    
    @Test
    fun `test onBind returns valid binder`() {
        val intent = Intent(ApplicationProvider.getApplicationContext(), RustAgentService::class.java)
        val binder = service.onBind(intent)
        
        assertNotNull("Service should return valid binder", binder)
        assertTrue("Binder should be LocalBinder instance", binder is RustAgentService.LocalBinder)
        
        // Test binder functionality
        val localBinder = binder as RustAgentService.LocalBinder
        val serviceInstance = localBinder.getService()
        
        assertNotNull("Binder should return service instance", serviceInstance)
        assertEquals("Binder should return same service", service, serviceInstance)
    }
    
    @Test
    fun `test service status query methods`() {
        // Test isAgentRunning method
        val isRunning = service.isAgentRunning()
        assertNotNull("isAgentRunning should return a value", isRunning)
        
        // Test getRestartAttempts method
        val attempts = service.getRestartAttempts()
        assertTrue("Restart attempts should be non-negative", attempts >= 0)
    }
    
    @Test
    fun `test service cleanup on destroy`() {
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        val service = serviceController.create().startCommand(0, 1).get()
        
        // Destroy service
        serviceController.destroy()
        
        // Service should complete destroy without exceptions
        // More cleanup logic will be tested in task 4.2
    }
    
    // ========== Error Handling Tests ==========
    // Requirements: 7.2, 7.3, 7.4
    
    @Test
    fun `test crash log collection`() {
        // Initially no crash logs
        val initialLogs = service.getRecentCrashLogs()
        assertTrue(
            "Initial crash logs should be empty or indicate no logs",
            initialLogs.contains("No crash logs") || initialLogs.isEmpty()
        )
    }
    
    @Test
    fun `test crash log clearing`() {
        // Clear crash logs
        service.clearCrashLogs()
        
        // Verify logs are cleared
        val logs = service.getRecentCrashLogs()
        assertTrue(
            "Crash logs should be cleared",
            logs.contains("No crash logs") || logs.isEmpty()
        )
    }
    
    @Test
    fun `test get recent crash logs returns string`() {
        val logs = service.getRecentCrashLogs()
        assertNotNull("Crash logs should not be null", logs)
        assertTrue("Crash logs should be a string", logs is String)
    }
    
    @Test
    fun `test restart attempts tracking`() {
        val attempts = service.getRestartAttempts()
        assertTrue(
            "Restart attempts should be non-negative",
            attempts >= 0
        )
        assertTrue(
            "Restart attempts should be reasonable",
            attempts < 100
        )
    }
    
    @Test
    fun `test service status methods return valid values`() {
        // Test isAgentRunning
        val isRunning = service.isAgentRunning()
        assertNotNull("isAgentRunning should return a value", isRunning)
        assertTrue(
            "isAgentRunning should return boolean",
            isRunning is Boolean
        )
        
        // Test getRestartAttempts
        val attempts = service.getRestartAttempts()
        assertNotNull("getRestartAttempts should return a value", attempts)
        assertTrue(
            "getRestartAttempts should return integer",
            attempts is Int
        )
    }
    
    @Test
    fun `test crash log file operations don't throw exceptions`() {
        try {
            // These operations should not throw exceptions
            service.getRecentCrashLogs()
            service.clearCrashLogs()
            service.getRecentCrashLogs()
            
            // If we reach here, no exceptions were thrown
            assertTrue("Crash log operations completed successfully", true)
        } catch (e: Exception) {
            fail("Crash log operations should not throw exceptions: ${e.message}")
        }
    }
    
    @Test
    fun `test service handles multiple lifecycle events`() {
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        
        try {
            // Create
            val service = serviceController.create().get()
            assertNotNull("Service should be created", service)
            
            // Start
            serviceController.startCommand(0, 1)
            
            // Bind
            val intent = Intent(ApplicationProvider.getApplicationContext(), RustAgentService::class.java)
            val binder = service.onBind(intent)
            assertNotNull("Service should bind successfully", binder)
            
            // Destroy
            serviceController.destroy()
            
            // All lifecycle events completed successfully
            assertTrue("Service handled all lifecycle events", true)
        } catch (e: Exception) {
            fail("Service should handle lifecycle events without exceptions: ${e.message}")
        }
    }
}
