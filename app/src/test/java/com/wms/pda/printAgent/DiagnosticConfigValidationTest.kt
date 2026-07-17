package com.wms.pda.printAgent

import org.junit.Assert.*
import org.junit.Test

/**
 * Unit tests for DiagnosticActivity validation functions.
 * Tests the MAC address and URL validation logic used in saveConfigFromUI().
 * Requirements: 1.3, 2.3
 */
class DiagnosticConfigValidationTest {

    // Mirrors DiagnosticActivity.isValidMacAddress()
    private fun isValidMacAddress(mac: String): Boolean {
        return mac.matches(Regex("^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$"))
    }

    // Mirrors DiagnosticActivity.isValidUrl()
    private fun isValidUrl(url: String): Boolean {
        return url.startsWith("http://") || url.startsWith("https://")
    }

    // --- isValidMacAddress tests ---

    @Test
    fun testMacAddress_validUppercase() {
        assertTrue(isValidMacAddress("DC:0D:30:EF:00:DB"))
    }

    @Test
    fun testMacAddress_validLowercase() {
        assertTrue(isValidMacAddress("dc:0d:30:ef:00:db"))
    }

    @Test
    fun testMacAddress_validMixedCase() {
        assertTrue(isValidMacAddress("AA:bb:CC:dd:EE:ff"))
    }

    @Test
    fun testMacAddress_tooShort() {
        assertFalse(isValidMacAddress("DC:0D:30:EF:00"))
    }

    @Test
    fun testMacAddress_tooLong() {
        assertFalse(isValidMacAddress("DC:0D:30:EF:00:DB:AA"))
    }

    @Test
    fun testMacAddress_missingColons() {
        assertFalse(isValidMacAddress("DC0D30EF00DB"))
    }

    @Test
    fun testMacAddress_wrongSeparator() {
        assertFalse(isValidMacAddress("DC-0D-30-EF-00-DB"))
    }

    @Test
    fun testMacAddress_empty() {
        assertFalse(isValidMacAddress(""))
    }

    @Test
    fun testMacAddress_invalidHexChars() {
        assertFalse(isValidMacAddress("ZZ:0D:30:EF:00:DB"))
    }

    // --- isValidUrl tests ---

    @Test
    fun testUrl_httpPrefix() {
        assertTrue(isValidUrl("http://192.168.1.122"))
    }

    @Test
    fun testUrl_httpsPrefix() {
        assertTrue(isValidUrl("https://wms.example.com"))
    }

    @Test
    fun testUrl_httpWithPort() {
        assertTrue(isValidUrl("http://192.168.1.122:8080"))
    }

    @Test
    fun testUrl_httpsWithPath() {
        assertTrue(isValidUrl("https://wms.example.com/api/v1"))
    }

    @Test
    fun testUrl_noProtocol() {
        assertFalse(isValidUrl("192.168.1.122:8080"))
    }

    @Test
    fun testUrl_ftpProtocol() {
        assertFalse(isValidUrl("ftp://192.168.1.122"))
    }

    @Test
    fun testUrl_empty() {
        assertFalse(isValidUrl(""))
    }

    @Test
    fun testUrl_justSlashes() {
        assertFalse(isValidUrl("//192.168.1.122"))
    }
}
