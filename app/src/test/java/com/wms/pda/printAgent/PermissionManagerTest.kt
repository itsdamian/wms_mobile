package com.wms.pda.printAgent

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import androidx.test.core.app.ApplicationProvider
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.mockito.Mock
import org.mockito.Mockito.*
import org.mockito.MockitoAnnotations
import org.mockito.kotlin.any
import org.mockito.kotlin.argumentCaptor
import org.mockito.kotlin.verify
import org.mockito.kotlin.whenever
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

/**
 * Unit tests for PermissionManager
 * Tests permission logic for different Android versions
 * Requirements: 5.1, 5.2, 5.3, 5.5
 */
@RunWith(RobolectricTestRunner::class)
class PermissionManagerTest {
    
    private lateinit var activity: Activity
    private lateinit var permissionManager: PermissionManager
    
    @Mock
    private lateinit var mockCallback: PermissionManager.PermissionCallback
    
    @Before
    fun setup() {
        MockitoAnnotations.openMocks(this)
        activity = Robolectric.buildActivity(Activity::class.java).create().get()
        permissionManager = PermissionManager(activity)
        permissionManager.setPermissionCallback(mockCallback)
    }
    
    /**
     * Test: Android version detection for SDK 31+
     * Requirement: 5.1, 5.2
     */
    @Test
    @Config(sdk = [Build.VERSION_CODES.S])
    fun testIsAndroid12OrAbove_returnsTrue_onAndroid12() {
        assertTrue(permissionManager.isAndroid12OrAbove())
    }
    
    /**
     * Test: Android version detection for SDK < 31
     * Requirement: 5.1, 5.3
     */
    @Test
    @Config(sdk = [Build.VERSION_CODES.R])
    fun testIsAndroid12OrAbove_returnsFalse_onAndroid11() {
        assertFalse(permissionManager.isAndroid12OrAbove())
    }
    
    /**
     * Test: Permission request result handling - all granted
     * Requirement: 5.5
     */
    @Test
    fun testOnRequestPermissionsResult_allGranted_callsOnPermissionsGranted() {
        val permissions = arrayOf(
            Manifest.permission.BLUETOOTH_CONNECT,
            Manifest.permission.BLUETOOTH_SCAN
        )
        val grantResults = intArrayOf(
            PackageManager.PERMISSION_GRANTED,
            PackageManager.PERMISSION_GRANTED
        )
        
        permissionManager.onRequestPermissionsResult(
            PermissionManager.BLUETOOTH_PERMISSION_REQUEST_CODE,
            permissions,
            grantResults
        )
        
        verify(mockCallback).onPermissionsGranted()
        verify(mockCallback, never()).onPermissionsDenied(any())
    }
    
    /**
     * Test: Wrong request code is ignored
     */
    @Test
    fun testOnRequestPermissionsResult_wrongRequestCode_ignored() {
        val permissions = arrayOf(Manifest.permission.BLUETOOTH_CONNECT)
        val grantResults = intArrayOf(PackageManager.PERMISSION_GRANTED)
        
        permissionManager.onRequestPermissionsResult(
            9999, // Wrong request code
            permissions,
            grantResults
        )
        
        verify(mockCallback, never()).onPermissionsGranted()
        verify(mockCallback, never()).onPermissionsDenied(any())
    }
    
    /**
     * Test: Callback can be set and retrieved
     */
    @Test
    fun testSetPermissionCallback_setsCallback() {
        val newCallback = mock(PermissionManager.PermissionCallback::class.java)
        permissionManager.setPermissionCallback(newCallback)
        
        // Trigger callback to verify it was set
        val permissions = arrayOf(Manifest.permission.BLUETOOTH_CONNECT)
        val grantResults = intArrayOf(PackageManager.PERMISSION_GRANTED)
        
        permissionManager.onRequestPermissionsResult(
            PermissionManager.BLUETOOTH_PERMISSION_REQUEST_CODE,
            permissions,
            grantResults
        )
        
        verify(newCallback).onPermissionsGranted()
    }
}
