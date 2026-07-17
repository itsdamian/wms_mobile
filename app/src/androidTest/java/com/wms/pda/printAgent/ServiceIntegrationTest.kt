package com.wms.pda.printAgent

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.IBinder
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.filters.LargeTest
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * End-to-end integration tests for Service and MainActivity
 * Requirements: 4.1
 */
@RunWith(AndroidJUnit4::class)
@LargeTest
class ServiceIntegrationTest {
    
    @get:Rule
    val activityRule = ActivityScenarioRule(MainActivity::class.java)
    
    @Test
    fun testServiceStartsWithApplication() {
        // Wait for activity to initialize
        Thread.sleep(2000)
        
        // Verify service is running by attempting to bind
        val context = ApplicationProvider.getApplicationContext<Context>()
        val latch = CountDownLatch(1)
        var serviceConnected = false
        
        val connection = object : ServiceConnection {
            override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
                serviceConnected = true
                latch.countDown()
            }
            
            override fun onServiceDisconnected(name: ComponentName?) {
                serviceConnected = false
            }
        }
        
        val intent = Intent(context, RustAgentService::class.java)
        val bound = context.bindService(intent, connection, Context.BIND_AUTO_CREATE)
        
        assertTrue("Service should be bindable", bound)
        
        // Wait for connection
        val connected = latch.await(5, TimeUnit.SECONDS)
        assertTrue("Service should connect within timeout", connected)
        assertTrue("Service should be connected", serviceConnected)
        
        // Cleanup
        context.unbindService(connection)
    }
    
    @Test
    fun testServiceBindingReturnsValidBinder() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val latch = CountDownLatch(1)
        var rustAgentService: RustAgentService? = null
        
        val connection = object : ServiceConnection {
            override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
                val binder = service as? RustAgentService.LocalBinder
                assertNotNull("Binder should not be null", binder)
                
                rustAgentService = binder?.getService()
                assertNotNull("Service should not be null", rustAgentService)
                
                latch.countDown()
            }
            
            override fun onServiceDisconnected(name: ComponentName?) {
                rustAgentService = null
            }
        }
        
        val intent = Intent(context, RustAgentService::class.java)
        context.bindService(intent, connection, Context.BIND_AUTO_CREATE)
        
        // Wait for connection
        val connected = latch.await(5, TimeUnit.SECONDS)
        assertTrue("Service should connect", connected)
        assertNotNull("Service instance should be available", rustAgentService)
        
        // Cleanup
        context.unbindService(connection)
    }
    
    @Test
    fun testServiceStatusQuery() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val latch = CountDownLatch(1)
        var agentRunning: Boolean? = null
        
        val connection = object : ServiceConnection {
            override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
                val binder = service as RustAgentService.LocalBinder
                val rustService = binder.getService()
                
                // Query service status
                agentRunning = rustService.isAgentRunning()
                
                latch.countDown()
            }
            
            override fun onServiceDisconnected(name: ComponentName?) {}
        }
        
        val intent = Intent(context, RustAgentService::class.java)
        context.bindService(intent, connection, Context.BIND_AUTO_CREATE)
        
        // Wait for connection
        latch.await(5, TimeUnit.SECONDS)
        
        // Status should be queryable (may be true or false depending on binary availability)
        assertNotNull("Agent status should be queryable", agentRunning)
        
        // Cleanup
        context.unbindService(connection)
    }
    
    @Test
    fun testServicePersistsAfterActivityDestroy() {
        // Launch activity
        activityRule.scenario.onActivity { activity ->
            assertNotNull("Activity should be created", activity)
        }
        
        // Close activity
        activityRule.scenario.close()
        
        // Service should still be running
        val context = ApplicationProvider.getApplicationContext<Context>()
        val latch = CountDownLatch(1)
        var serviceStillRunning = false
        
        val connection = object : ServiceConnection {
            override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
                serviceStillRunning = true
                latch.countDown()
            }
            
            override fun onServiceDisconnected(name: ComponentName?) {}
        }
        
        val intent = Intent(context, RustAgentService::class.java)
        val bound = context.bindService(intent, connection, Context.BIND_AUTO_CREATE)
        
        assertTrue("Service should still be bindable after activity destroy", bound)
        
        latch.await(5, TimeUnit.SECONDS)
        assertTrue("Service should still be running", serviceStillRunning)
        
        // Cleanup
        context.unbindService(connection)
    }
}
