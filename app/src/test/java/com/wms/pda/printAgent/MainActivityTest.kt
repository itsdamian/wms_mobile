package com.wms.pda.printAgent

import android.Manifest
import android.app.Application
import android.webkit.WebSettings
import android.webkit.WebView
import androidx.test.core.app.ApplicationProvider
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.mockito.Mock
import org.mockito.Mockito.*
import org.mockito.MockitoAnnotations
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

/**
 * Unit tests for MainActivity WebView configuration
 * Tests Requirements: 1.1, 1.2, 1.3, 1.5
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [26, 31, 34]) // Test on Android 8.0, 12, and 14
class MainActivityTest {

    private lateinit var activity: MainActivity
    private lateinit var webView: WebView

    @Before
    fun setup() {
        MockitoAnnotations.openMocks(this)

        // Robolectric does not auto-grant dangerous/runtime permissions from
        // the manifest, so without this MainActivity's permission check shows
        // the explanation dialog instead of initializing the WebView.
        shadowOf(ApplicationProvider.getApplicationContext<Application>()).grantPermissions(
            Manifest.permission.BLUETOOTH,
            Manifest.permission.BLUETOOTH_ADMIN,
            Manifest.permission.BLUETOOTH_CONNECT,
            Manifest.permission.BLUETOOTH_SCAN,
            Manifest.permission.POST_NOTIFICATIONS
        )

        activity = Robolectric.buildActivity(MainActivity::class.java)
            .create()
            .get()

        // Get WebView reference from activity
        webView = activity.findViewById(R.id.webView)
    }

    @Test
    fun `test WebView is initialized`() {
        // Verify WebView exists
        assert(webView != null)
    }

    @Test
    fun `test JavaScript is enabled`() {
        // Requirement 1.1, 1.2: JavaScript must be enabled for WMS frontend
        assertTrue(
            webView.settings.javaScriptEnabled,
            "JavaScript should be enabled"
        )
    }

    @Test
    fun `test DOM storage is enabled`() {
        // Requirement 1.2: DOM storage must be enabled for localStorage/sessionStorage
        assertTrue(
            webView.settings.domStorageEnabled,
            "DOM storage should be enabled"
        )
    }

    @Test
    fun `test Mixed Content mode is set to ALWAYS_ALLOW`() {
        // Requirement 1.2, 1.3: Must allow HTTPS page to access HTTP localhost
        assertEquals(
            WebSettings.MIXED_CONTENT_ALWAYS_ALLOW,
            webView.settings.mixedContentMode,
            "Mixed content mode should be ALWAYS_ALLOW"
        )
    }

    @Test
    fun `test file access is disabled for security`() {
        // Security requirement: File access should be disabled
        assertFalse(
            webView.settings.allowFileAccess,
            "File access should be disabled for security"
        )
        assertFalse(
            webView.settings.allowContentAccess,
            "Content access should be disabled for security"
        )
    }

    @Test
    fun `test WebViewClient is set`() {
        // Requirement 1.1, 1.3: Custom WebViewClient should be set
        assert(webView.webViewClient != null)
    }

    @Test
    fun `test zoom controls are configured`() {
        // User experience: Zoom should be supported but controls hidden
        assertTrue(
            webView.settings.supportZoom(),
            "Zoom should be supported"
        )
        assertTrue(
            webView.settings.builtInZoomControls,
            "Built-in zoom controls should be enabled"
        )
        assertFalse(
            webView.settings.displayZoomControls,
            "Zoom controls should not be displayed"
        )
    }

    @Test
    fun `test viewport and overview mode are configured`() {
        // Improve rendering for responsive web apps
        assertTrue(
            webView.settings.useWideViewPort,
            "Wide viewport should be enabled"
        )
        assertTrue(
            webView.settings.loadWithOverviewMode,
            "Load with overview mode should be enabled"
        )
    }

    @Test
    fun `test cache mode is set to default`() {
        // Performance: Default cache mode for better performance
        assertEquals(
            WebSettings.LOAD_DEFAULT,
            webView.settings.cacheMode,
            "Cache mode should be LOAD_DEFAULT"
        )
    }

    @Test
    fun `test user agent contains WMSPrintAgent identifier`() {
        // Debugging: User agent should contain app identifier
        val userAgent = webView.settings.userAgentString
        assertTrue(
            userAgent.contains("WMSPrintAgent"),
            "User agent should contain WMSPrintAgent identifier"
        )
    }

    @Test
    fun `test WebView configuration is compatible with Android 8_0`() {
        // Requirement 1.5: Must work on Android 8.0 (SDK 26)
        // This test runs with @Config(sdk = [26])
        // If we reach here without crashes, configuration is compatible
        assertTrue(webView.settings.javaScriptEnabled)
        assertTrue(webView.settings.domStorageEnabled)
    }
}
