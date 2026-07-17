package com.wms.pda.printAgent

import android.app.Notification
import android.content.Intent
import android.os.Build
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

/**
 * Unit tests for RustAgentService lifecycle
 * Tests service creation, foreground notification, and lifecycle management
 * Requirements: 4.1, 4.2, 4.5
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [26])
class ServiceLifecycleTest {
    
    private lateinit var service: RustAgentService
    
    @Before
    fun setup() {
        // Create service controller
        val serviceController = Robolectric.buildService(RustAgentService::class.java)
        service = serviceController.create().get()
    }
    
    /**
     * Test: Service is created successfully
     * Requirement: 4.1
     */
    @Test
    fun testService_createdSuccessfully() {
        assertNotNull(service, "Service should be created")
    }
    
    /**
     * Test: Service starts in foreground with notification
     * Requirement: 4.2, 4.5
     */
    @Test
    @Config(sdk = [Build.VERSION_CODES.O])
    fun testService_startsInForeground() {
        val intent = Intent()
        val result = service.onStartCommand(intent, 0, 1)
        
        // Verify START_STICKY is returned
        assertEquals(
            android.app.Service.START_STICKY,
            result,
            "Service should return START_STICKY"
        )
        
        // Verify service is in foreground
        val shadowService = shadowOf(service)
        assertTrue(
            shadowService.isForegroundStopped == false,
            "Service should be running in foreground"
        )
        
        // Verify notification exists
        val notification = shadowService.lastForegroundNotification
        assertNotNull(notification, "Foreground notification should exist")
    }
    
    /**
     * Test: Notification channel is created on Android 8+
     * Requirement: 4.2
     */
    @Test
    @Config(sdk = [Build.VERSION_CODES.O])
    fun testService_createsNotificationChannel() {
        val intent = Intent()
        service.onStartCommand(intent, 0, 1)
        
        val notificationManager = service.getSystemService(android.app.NotificationManager::class.java)
        val channel = notificationManager.getNotificationChannel("rust_agent_channel")
        
        assertNotNull(channel, "Notification channel should be created")
        assertEquals("Rust Print Agent", channel.name.toString())
        assertEquals(
            android.app.NotificationManager.IMPORTANCE_LOW,
            channel.importance,
            "Channel importance should be LOW"
        )
    }
    
    /**
     * Test: Service returns START_STICKY for auto-restart
     * Requirement: 4.1, 4.6
     */
    @Test
    fun testService_returnsStartSticky() {
        val intent = Intent()
        val result = service.onStartCommand(intent, 0, 1)
        
        assertEquals(
            android.app.Service.START_STICKY,
            result,
            "Service should return START_STICKY for auto-restart"
        )
    }
    
    /**
     * Test: Service can be bound
     * Requirement: 4.1
     */
    @Test
    fun testService_canBeBound() {
        val intent = Intent()
        val binder = service.onBind(intent)
        
        assertNotNull(binder, "Service should return a binder")
        assertTrue(
            binder is RustAgentService.LocalBinder,
            "Binder should be LocalBinder type"
        )
        
        val localBinder = binder as RustAgentService.LocalBinder
        val boundService = localBinder.getService()
        
        assertEquals(service, boundService, "Bound service should be the same instance")
    }
    
    /**
     * Test: Service cleanup on destroy
     * Requirement: 4.5
     */
    @Test
    fun testService_cleansUpOnDestroy() {
        // Start service first
        val intent = Intent()
        service.onStartCommand(intent, 0, 1)
        
        // Destroy service
        service.onDestroy()
        
        // Verify agent is stopped
        val isRunning = service.isAgentRunning()
        assertTrue(!isRunning, "Agent should be stopped after service destroy")
    }
    
    /**
     * Test: Service handles null intent gracefully
     * Requirement: 4.1
     */
    @Test
    fun testService_handlesNullIntent() {
        val result = service.onStartCommand(null, 0, 1)
        
        assertEquals(
            android.app.Service.START_STICKY,
            result,
            "Service should handle null intent and return START_STICKY"
        )
    }
    
    /**
     * Test: Multiple onStartCommand calls are handled
     * Requirement: 4.1
     */
    @Test
    fun testService_handlesMultipleStartCommands() {
        val intent = Intent()
        
        val result1 = service.onStartCommand(intent, 0, 1)
        val result2 = service.onStartCommand(intent, 0, 2)
        
        assertEquals(android.app.Service.START_STICKY, result1)
        assertEquals(android.app.Service.START_STICKY, result2)
    }
}
