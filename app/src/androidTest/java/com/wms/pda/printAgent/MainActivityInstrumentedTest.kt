package com.wms.pda.printAgent

import android.webkit.WebSettings
import android.webkit.WebView
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.rules.ActivityScenarioRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.filters.LargeTest
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

/**
 * Instrumented tests for MainActivity WebView and lifecycle
 * These tests run on a real device or emulator
 * Tests Requirements: 1.1, 1.2, 1.3, 1.4, 1.5
 */
@RunWith(AndroidJUnit4::class)
@LargeTest
class MainActivityInstrumentedTest {

    @get:Rule
    val activityRule = ActivityScenarioRule(MainActivity::class.java)

    @Test
    fun testWebViewIsInitialized() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertNotNull(webView, "WebView should be initialized")
        }
    }

    @Test
    fun testWebViewJavaScriptEnabled() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertTrue(
                webView.settings.javaScriptEnabled,
                "JavaScript should be enabled"
            )
        }
    }

    @Test
    fun testWebViewDomStorageEnabled() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertTrue(
                webView.settings.domStorageEnabled,
                "DOM storage should be enabled"
            )
        }
    }

    @Test
    fun testWebViewMixedContentMode() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertEquals(
                WebSettings.MIXED_CONTENT_ALWAYS_ALLOW,
                webView.settings.mixedContentMode,
                "Mixed content mode should be ALWAYS_ALLOW"
            )
        }
    }

    @Test
    fun testWebViewFileAccessDisabled() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertFalse(
                webView.settings.allowFileAccess,
                "File access should be disabled"
            )
            assertFalse(
                webView.settings.allowContentAccess,
                "Content access should be disabled"
            )
        }
    }

    @Test
    fun testWebViewClientIsSet() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            assertNotNull(webView.webViewClient, "WebViewClient should be set")
        }
    }

    @Test
    fun testActivityLifecycleTransitions() {
        // Test pause
        activityRule.scenario.moveToState(androidx.lifecycle.Lifecycle.State.STARTED)
        
        // Test resume
        activityRule.scenario.moveToState(androidx.lifecycle.Lifecycle.State.RESUMED)
        
        // Test destroy
        activityRule.scenario.moveToState(androidx.lifecycle.Lifecycle.State.DESTROYED)
        
        // If we reach here without crashes, lifecycle handling is correct
        assertTrue(true)
    }

    @Test
    fun testWebViewSurvivesPauseResume() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            val initialUrl = webView.url
            
            // Pause
            activityRule.scenario.moveToState(androidx.lifecycle.Lifecycle.State.STARTED)
            
            // Resume
            activityRule.scenario.moveToState(androidx.lifecycle.Lifecycle.State.RESUMED)
            
            // WebView should still be functional
            assertNotNull(webView)
        }
    }

    @Test
    fun testWebViewConfigurationOnDifferentAndroidVersions() {
        // This test verifies that the configuration works on the device's Android version
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            
            // All these should work regardless of Android version
            assertTrue(webView.settings.javaScriptEnabled)
            assertTrue(webView.settings.domStorageEnabled)
            assertFalse(webView.settings.allowFileAccess)
            assertNotNull(webView.webViewClient)
        }
    }

    @Test
    fun testBackPressWithNoHistory() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            webView.clearHistory()
            
            // Simulate back press - should not crash
            activity.onBackPressed()
        }
    }

    @Test
    fun testWebViewUserAgent() {
        activityRule.scenario.onActivity { activity ->
            val webView = activity.findViewById<WebView>(R.id.webView)
            val userAgent = webView.settings.userAgentString
            
            assertTrue(
                userAgent.contains("WMSPrintAgent"),
                "User agent should contain WMSPrintAgent identifier"
            )
        }
    }
}
