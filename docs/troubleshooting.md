# Troubleshooting Guide

## Overview

This guide helps diagnose and resolve common issues with the PDA Local Print Agent. Issues are organized by category with symptoms, causes, and solutions.

## Quick Diagnostics

Run these commands to gather diagnostic information:

```bash
# Check if app is installed
adb shell pm list packages | grep com.wms.pda.printAgent

# Check if service is running
adb shell dumpsys activity services com.wms.pda.printAgent

# View real-time logs
adb logcat | grep -E "RustAgent|PrintAgent|Bluetooth"

# Check memory usage
adb shell dumpsys meminfo com.wms.pda.printAgent

# Check Bluetooth status
adb shell dumpsys bluetooth_manager
```

## Installation Issues

### App Won't Install

**Symptoms**:
- APK installation fails
- Error: "App not installed"

**Possible Causes**:
1. Incompatible Android version (< 8.0)
2. Insufficient storage space
3. Corrupted APK file
4. Conflicting package signature

**Solutions**:

1. **Check Android version**:
   ```bash
   adb shell getprop ro.build.version.sdk
   ```
   Must be >= 26 (Android 8.0)

2. **Check available storage**:
   ```bash
   adb shell df /data
   ```
   Ensure at least 100MB free space

3. **Verify APK integrity**:
   ```bash
   # Check APK signature
   apksigner verify app-release-signed.apk
   
   # Check APK structure
   unzip -l app-release-signed.apk
   ```

4. **Uninstall existing version**:
   ```bash
   adb uninstall com.wms.pda.printAgent
   adb install app-release-signed.apk
   ```

### Missing Native Libraries

**Symptoms**:
- App crashes immediately on launch
- Error: "java.lang.UnsatisfiedLinkError"

**Cause**: Rust .so files missing or wrong architecture

**Solutions**:

1. **Verify .so files in APK**:
   ```bash
   unzip -l app-release-signed.apk | grep librust_agent.so
   ```
   Should show:
   - `lib/arm64-v8a/librust_agent.so`
   - `lib/armeabi-v7a/librust_agent.so`

2. **Check device architecture**:
   ```bash
   adb shell getprop ro.product.cpu.abi
   ```

3. **Rebuild with correct targets**:
   ```bash
   cd rust-agent
   cargo build --target aarch64-linux-android --release
   cargo build --target armv7-linux-androideabi --release
   ```

## Permission Issues

### Bluetooth Permissions Denied

**Symptoms**:
- App requests permissions but they're not granted
- Bluetooth features don't work
- Error: "BT_PERMISSION_DENIED"

**Solutions**:

1. **Grant permissions manually** (Android 12+):
   ```bash
   adb shell pm grant com.wms.pda.printAgent android.permission.BLUETOOTH_CONNECT
   adb shell pm grant com.wms.pda.printAgent android.permission.BLUETOOTH_SCAN
   ```

2. **Grant permissions manually** (Android 8-11):
   ```bash
   adb shell pm grant com.wms.pda.printAgent android.permission.BLUETOOTH
   adb shell pm grant com.wms.pda.printAgent android.permission.BLUETOOTH_ADMIN
   ```

3. **Check granted permissions**:
   ```bash
   adb shell dumpsys package com.wms.pda.printAgent | grep permission
   ```

4. **Reset app permissions**:
   - Settings → Apps → PDA Print Agent → Permissions
   - Revoke and re-grant permissions

### Foreground Service Permission

**Symptoms**:
- Service won't start
- Error: "ForegroundServiceStartNotAllowedException"

**Cause**: Missing FOREGROUND_SERVICE permission (Android 9+)

**Solution**:

Verify AndroidManifest.xml includes:
```xml
<uses-permission android:name="android.permission.FOREGROUND_SERVICE" />
```

## Service Issues

### Service Not Starting

**Symptoms**:
- No foreground notification appears
- Rust agent not running
- Print requests fail with network error

**Diagnostic Steps**:

1. **Check service status**:
   ```bash
   adb shell dumpsys activity services com.wms.pda.printAgent.RustAgentService
   ```

2. **Check for crash logs**:
   ```bash
   adb logcat -d | grep -A 20 "FATAL EXCEPTION"
   ```

3. **Verify service in manifest**:
   ```bash
   aapt dump xmltree app-release-signed.apk AndroidManifest.xml | grep Service
   ```

**Solutions**:

1. **Restart the app**:
   ```bash
   adb shell am force-stop com.wms.pda.printAgent
   adb shell am start -n com.wms.pda.printAgent/.MainActivity
   ```

2. **Check battery optimization**:
   - Settings → Battery → Battery Optimization
   - Set app to "Not optimized"

3. **Verify notification channel**:
   ```bash
   adb shell dumpsys notification | grep com.wms.pda.printAgent
   ```

### Service Keeps Restarting

**Symptoms**:
- Notification appears and disappears repeatedly
- High battery drain
- Logs show repeated service starts

**Cause**: Rust agent crashing repeatedly

**Solutions**:

1. **Check Rust agent logs**:
   ```bash
   adb logcat | grep rust_agent
   ```

2. **Verify Rust binary**:
   ```bash
   adb shell ls -l /data/app/com.wms.pda.printAgent*/lib/arm64/librust_agent.so
   ```

3. **Check for missing dependencies**:
   ```bash
   adb shell ldd /data/app/com.wms.pda.printAgent*/lib/arm64/librust_agent.so
   ```

4. **Disable auto-restart temporarily**:
   Modify `RustAgentService.kt`:
   ```kotlin
   return START_NOT_STICKY // Instead of START_STICKY
   ```

## Rust Agent Issues

### Agent Not Responding

**Symptoms**:
- Health check fails: `fetch('http://127.0.0.1:3100/health')` times out
- Print requests fail with network error

**Diagnostic Steps**:

1. **Check if process is running**:
   ```bash
   adb shell ps | grep rust_agent
   ```

2. **Check if port is listening**:
   ```bash
   adb shell netstat -an | grep 3100
   ```

3. **Test from device**:
   ```bash
   adb shell curl http://127.0.0.1:3100/health
   ```

**Solutions**:

1. **Restart the service**:
   ```bash
   adb shell am stopservice com.wms.pda.printAgent/.RustAgentService
   adb shell am startservice com.wms.pda.printAgent/.RustAgentService
   ```

2. **Check port conflicts**:
   ```bash
   adb shell netstat -an | grep LISTEN
   ```
   If port 3100 is in use, modify config.json

3. **Verify Rust agent can execute**:
   ```bash
   adb shell run-as com.wms.pda.printAgent ls -l lib/
   ```

### Agent Crashes on Startup

**Symptoms**:
- Service starts but agent process dies immediately
- Logs show "Rust Agent crashed with code: X"

**Common Exit Codes**:
- **Exit code 1**: General error (check logs)
- **Exit code 139**: Segmentation fault (memory access error)
- **Exit code 134**: Abort signal (assertion failed)

**Solutions**:

1. **Check Rust panic logs**:
   ```bash
   adb logcat | grep -E "panic|RUST_BACKTRACE"
   ```

2. **Enable Rust backtrace**:
   Modify `RustAgentService.kt`:
   ```kotlin
   val env = mapOf("RUST_BACKTRACE" to "1")
   ProcessBuilder()
       .command(rustBinary.absolutePath)
       .environment().putAll(env)
       .start()
   ```

3. **Test Rust binary directly**:
   ```bash
   adb shell
   cd /data/app/com.wms.pda.printAgent*/lib/arm64/
   ./librust_agent.so
   ```

4. **Check for missing config**:
   Ensure config.json exists in app data directory

## Bluetooth Issues

### Cannot Connect to Printer

**Symptoms**:
- Print requests return "BT_DISCONNECTED"
- Logs show "Bluetooth connection failed"

**Diagnostic Steps**:

1. **Check Bluetooth is enabled**:
   ```bash
   adb shell settings get global bluetooth_on
   ```
   Should return `1`

2. **List paired devices**:
   ```bash
   adb shell dumpsys bluetooth_manager | grep "Bonded devices"
   ```

3. **Check printer MAC address**:
   Verify config.json has correct MAC address

**Solutions**:

1. **Enable Bluetooth**:
   ```bash
   adb shell svc bluetooth enable
   ```

2. **Pair the printer**:
   - Settings → Bluetooth
   - Scan for devices
   - Pair with printer (usually named "Printer-XXXX")

3. **Update config with correct MAC**:
   ```json
   {
     "bluetooth_device_mac": "AA:BB:CC:DD:EE:FF"
   }
   ```

4. **Test Bluetooth connection**:
   ```bash
   adb shell dumpsys bluetooth_manager | grep -A 5 "AA:BB:CC:DD:EE:FF"
   ```

### Connection Keeps Dropping

**Symptoms**:
- Print works intermittently
- Frequent "BT_DISCONNECTED" errors
- Logs show repeated reconnection attempts

**Possible Causes**:
1. Printer out of range
2. Bluetooth interference
3. Low printer battery
4. Faulty Bluetooth hardware

**Solutions**:

1. **Check signal strength**:
   - Keep device within 10 meters of printer
   - Remove obstacles between device and printer

2. **Check printer battery**:
   - Ensure printer is charged
   - Replace batteries if needed

3. **Reduce interference**:
   - Move away from WiFi routers
   - Turn off other Bluetooth devices

4. **Adjust reconnection settings**:
   ```json
   {
     "auto_reconnect": true,
     "max_reconnect_attempts": 10
   }
   ```

5. **Check for Bluetooth hardware issues**:
   ```bash
   adb shell dumpsys bluetooth_manager | grep -i error
   ```

### Printer Not Found

**Symptoms**:
- Error: "BT_DEVICE_NOT_FOUND"
- Printer doesn't appear in paired devices

**Solutions**:

1. **Make printer discoverable**:
   - Turn printer off and on
   - Press pairing button (if available)
   - Check printer manual for pairing mode

2. **Clear Bluetooth cache**:
   ```bash
   adb shell pm clear com.android.bluetooth
   ```
   Then restart device

3. **Forget and re-pair**:
   - Settings → Bluetooth
   - Tap printer → Forget
   - Scan and pair again

4. **Check printer compatibility**:
   - Verify printer supports SPP (Serial Port Profile)
   - Check printer firmware is up to date

## Print Issues

### Print Command Fails

**Symptoms**:
- Request returns 200 OK but nothing prints
- Printer doesn't respond

**Diagnostic Steps**:

1. **Verify command format**:
   - ZPL commands must start with `^XA` and end with `^XZ`
   - TSPL commands must be properly formatted

2. **Test with simple command**:
   ```javascript
   // ZPL test
   fetch('http://127.0.0.1:3100/print', {
     method: 'POST',
     headers: { 'Content-Type': 'application/json' },
     body: JSON.stringify({
       command: '^XA^FO50,50^ADN,36,20^FDTest^FS^XZ'
     })
   });
   ```

3. **Check printer status**:
   - Verify printer has paper
   - Check for paper jams
   - Ensure printer is not in error state

**Solutions**:

1. **Validate command syntax**:
   - Use printer manufacturer's documentation
   - Test commands with printer's official software first

2. **Check printer settings**:
   - Verify label size matches command
   - Check darkness/contrast settings
   - Ensure correct print mode (tear-off, peel-off, etc.)

3. **Enable verbose logging**:
   ```json
   {
     "log_level": "debug"
   }
   ```
   Then check logs for Bluetooth transmission details

### Slow Print Performance

**Symptoms**:
- Print requests take > 3 seconds
- High latency between request and print

**Diagnostic Steps**:

1. **Measure latency**:
   ```javascript
   const start = Date.now();
   await fetch('http://127.0.0.1:3100/print', { /* ... */ });
   console.log('Latency:', Date.now() - start, 'ms');
   ```

2. **Check system load**:
   ```bash
   adb shell top -n 1 | grep com.wms.pda.printAgent
   ```

3. **Monitor memory**:
   ```bash
   adb shell dumpsys meminfo com.wms.pda.printAgent
   ```

**Solutions**:

1. **Reduce command size**:
   - Minimize unnecessary ZPL/TSPL commands
   - Avoid large graphics if possible

2. **Check Bluetooth connection quality**:
   - Move closer to printer
   - Reduce interference

3. **Optimize device performance**:
   - Close unnecessary apps
   - Clear device cache
   - Restart device

4. **Adjust timeout**:
   ```json
   {
     "request_timeout_secs": 5
   }
   ```

## WebView Issues

### WebView Not Loading

**Symptoms**:
- Blank screen on app launch
- WebView shows error page

**Diagnostic Steps**:

1. **Check WebView logs**:
   ```bash
   adb logcat | grep -i webview
   ```

2. **Test URL accessibility**:
   ```bash
   curl -I https://wms.example.com
   ```

3. **Check network connectivity**:
   ```bash
   adb shell ping -c 3 8.8.8.8
   ```

**Solutions**:

1. **Verify WMS URL in config**:
   ```json
   {
     "wms_frontend_url": "https://wms.example.com"
   }
   ```

2. **Check Internet permission**:
   Verify AndroidManifest.xml includes:
   ```xml
   <uses-permission android:name="android.permission.INTERNET" />
   ```

3. **Clear WebView cache**:
   ```bash
   adb shell pm clear com.wms.pda.printAgent
   ```

4. **Update WebView**:
   ```bash
   adb shell pm list packages | grep webview
   ```
   Update Android System WebView from Play Store

### Mixed Content Blocked

**Symptoms**:
- HTTPS frontend can't access HTTP agent
- Console error: "Mixed Content"

**Cause**: WebView blocking HTTP requests from HTTPS page

**Solution**:

Verify MainActivity.kt has:
```kotlin
webView.settings.mixedContentMode = WebSettings.MIXED_CONTENT_ALWAYS_ALLOW
```

## Configuration Issues

### Config Not Loading

**Symptoms**:
- App uses default values instead of config.json
- Changes to config.json have no effect

**Diagnostic Steps**:

1. **Check config file exists**:
   ```bash
   adb shell run-as com.wms.pda.printAgent ls files/config.json
   ```

2. **View config contents**:
   ```bash
   adb shell run-as com.wms.pda.printAgent cat files/config.json
   ```

3. **Check config syntax**:
   ```bash
   # Pull config and validate JSON
   adb pull /data/data/com.wms.pda.printAgent/files/config.json
   cat config.json | jq .
   ```

**Solutions**:

1. **Create config file**:
   ```bash
   adb push config.example.json /sdcard/config.json
   adb shell run-as com.wms.pda.printAgent cp /sdcard/config.json files/config.json
   ```

2. **Fix JSON syntax**:
   - Ensure valid JSON format
   - Check for trailing commas
   - Verify quotes are correct

3. **Restart app to reload config**:
   ```bash
   adb shell am force-stop com.wms.pda.printAgent
   adb shell am start -n com.wms.pda.printAgent/.MainActivity
   ```

### Hot-Reload Not Working

**Symptoms**:
- Config changes don't apply automatically
- Must restart app for changes to take effect

**Cause**: Hot-reload monitor not running or file not detected as changed

**Solutions**:

1. **Verify hot-reload is enabled**:
   Check Rust logs for "Config file changed, reloading"

2. **Manually trigger reload**:
   ```bash
   # Touch the file to update timestamp
   adb shell run-as com.wms.pda.printAgent touch files/config.json
   ```

3. **Check file permissions**:
   ```bash
   adb shell run-as com.wms.pda.printAgent ls -l files/config.json
   ```

4. **Increase check interval** (if needed):
   Modify `config.rs`:
   ```rust
   config_manager.start_hot_reload_monitor(Duration::from_secs(2));
   ```

## Performance Issues

### High Memory Usage

**Symptoms**:
- App uses > 100MB memory
- Device becomes slow
- App killed by system

**Diagnostic Steps**:

1. **Check memory usage**:
   ```bash
   adb shell dumpsys meminfo com.wms.pda.printAgent
   ```

2. **Monitor over time**:
   ```bash
   while true; do
     adb shell dumpsys meminfo com.wms.pda.printAgent | grep "TOTAL"
     sleep 5
   done
   ```

**Solutions**:

1. **Check for memory leaks**:
   - Run app for extended period
   - Monitor memory growth
   - Use Android Profiler in Android Studio

2. **Clear WebView cache periodically**:
   ```kotlin
   webView.clearCache(true)
   webView.clearHistory()
   ```

3. **Limit log file size**:
   ```json
   {
     "log_level": "info"  // Use "warn" or "error" for production
   }
   ```

4. **Restart service periodically**:
   Implement scheduled service restart (e.g., daily at 3 AM)

### High CPU Usage

**Symptoms**:
- Device gets hot
- Battery drains quickly
- CPU usage > 20% when idle

**Diagnostic Steps**:

1. **Check CPU usage**:
   ```bash
   adb shell top -n 1 | grep com.wms.pda.printAgent
   ```

2. **Profile with systrace**:
   ```bash
   python systrace.py -a com.wms.pda.printAgent -t 10
   ```

**Solutions**:

1. **Check for busy loops**:
   - Review Rust agent code for tight loops
   - Ensure proper sleep/await in monitoring threads

2. **Reduce polling frequency**:
   ```rust
   // Increase sleep duration in monitoring loops
   sleep(Duration::from_secs(10)).await;
   ```

3. **Optimize Bluetooth monitoring**:
   - Use event-based detection instead of polling
   - Increase connection check interval

## Logging and Debugging

### Enable Verbose Logging

**Android logs**:
```bash
adb logcat -v time | grep -E "RustAgent|PrintAgent|Bluetooth"
```

**Rust logs**:
```json
{
  "log_level": "debug"  // or "trace" for maximum verbosity
}
```

**Save logs to file**:
```bash
adb logcat -v time > app_logs.txt
```

### Common Log Messages

| Message | Meaning | Action |
|---------|---------|--------|
| "Rust Agent started successfully" | Agent running | Normal |
| "Bluetooth connection established" | Connected to printer | Normal |
| "Bluetooth connection lost" | Disconnected | Check printer |
| "Attempting reconnect #X" | Reconnecting | Wait or check printer |
| "Max reconnect attempts exceeded" | Can't reconnect | Re-pair printer |
| "Config file changed, reloading" | Hot-reload triggered | Normal |
| "Permission denied" | Missing permissions | Grant permissions |

## Getting Help

If you've tried the solutions above and still have issues:

1. **Gather diagnostic information**:
   ```bash
   # Create diagnostic bundle
   adb logcat -d > logs.txt
   adb shell dumpsys activity services com.wms.pda.printAgent > service_dump.txt
   adb shell dumpsys meminfo com.wms.pda.printAgent > memory_dump.txt
   adb bugreport bugreport.zip
   ```

2. **Document the issue**:
   - Exact error message
   - Steps to reproduce
   - Device model and Android version
   - App version
   - When the issue started

3. **Contact support**:
   - Email: [support@example.com]
   - Include diagnostic files
   - Describe troubleshooting steps already tried

## Requirements Satisfied

This troubleshooting guide addresses issues related to all requirements, particularly:

- **Requirement 7.1-7.6**: Error handling and system stability
- **Requirement 5.1-5.6**: Permission management
- **Requirement 3.1-3.6**: Bluetooth connection management
- **Requirement 4.1-4.6**: Foreground service management

## Version History

| Version | Date | Changes |
|---------|------|---------|
| 1.0.0   | 2026-02-25 | Initial troubleshooting guide |

---

For more information, see:
- [API Documentation](api-documentation.md)
- [Configuration Guide](configuration.md)
- [Testing Guide](testing-guide.md)
- [Deployment Checklist](deployment-checklist.md)
