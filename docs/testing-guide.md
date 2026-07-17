# Testing Guide

This guide covers testing procedures for the WMS PDA Print Agent application.

## Prerequisites

### For APK Testing
- Android device or emulator running Android 8.0 (API 26) or higher
- USB debugging enabled on physical device
- ADB (Android Debug Bridge) installed and in PATH

### For Bluetooth Testing
- Physical Android device (Bluetooth doesn't work well in emulators)
- Bluetooth label printer (supporting SPP profile)
- Printer paired with the device

## Building Test APKs

### Debug APK (Development)

```bash
# Build debug APK (no signing required)
./gradlew assembleDebug

# Output location
app/build/outputs/apk/debug/app-debug.apk
```

### Release APK (Production)

```bash
# Build release APK (requires signing)
./gradlew assembleRelease

# Output location
app/build/outputs/apk/release/app-release-unsigned.apk
```

See [signing-guide.md](signing-guide.md) for signing instructions.

## Installing APKs

### Using ADB

```bash
# List connected devices
adb devices

# Install APK
adb install app/build/outputs/apk/debug/app-debug.apk

# Install and replace existing app
adb install -r app/build/outputs/apk/debug/app-debug.apk

# Install on specific device
adb -s <device-id> install app/build/outputs/apk/debug/app-debug.apk

# Uninstall app
adb uninstall com.wms.pda.printAgent
```

### Using Android Studio

1. Open project in Android Studio
2. Connect device or start emulator
3. Click "Run" (Shift+F10)
4. Select target device

## Testing Checklist

### 1. Installation Testing

- [ ] APK installs successfully on Android 8.0 device
- [ ] APK installs successfully on Android 12+ device
- [ ] App icon appears in launcher
- [ ] App opens without crashing

### 2. Permission Testing

#### Android 8.0 - 11
- [ ] App requests BLUETOOTH permission
- [ ] App requests BLUETOOTH_ADMIN permission
- [ ] App functions after granting permissions
- [ ] App shows error when permissions denied

#### Android 12+
- [ ] App requests BLUETOOTH_CONNECT permission
- [ ] App requests BLUETOOTH_SCAN permission
- [ ] App functions after granting permissions
- [ ] App shows error when permissions denied

### 3. WebView Testing

- [ ] WebView loads successfully
- [ ] JavaScript is enabled
- [ ] Can navigate to HTTPS URLs
- [ ] Can make requests to localhost (http://127.0.0.1:3100)
- [ ] Mixed content (HTTPS → HTTP) works
- [ ] Back button navigation works
- [ ] WebView survives app pause/resume

### 4. Foreground Service Testing

- [ ] Service starts when app launches
- [ ] Notification appears in notification bar
- [ ] Service continues running when app is backgrounded
- [ ] Service survives app being removed from recent apps
- [ ] Service can be stopped manually
- [ ] Service restarts after crash

### 5. Rust Agent Testing

- [ ] Rust agent process starts successfully
- [ ] HTTP server listens on port 3100
- [ ] /health endpoint responds
- [ ] /print endpoint accepts requests
- [ ] Agent restarts automatically after crash
- [ ] Agent logs are accessible

### 6. Bluetooth Testing

- [ ] Can detect paired Bluetooth devices
- [ ] Can connect to label printer
- [ ] Connection status is accurate
- [ ] Can send print commands
- [ ] Printer receives and prints labels
- [ ] Handles connection loss gracefully
- [ ] Auto-reconnect works after disconnection

### 7. Print Flow Testing

- [ ] Send simple ZPL command
- [ ] Send simple TSPL command
- [ ] Receive success response
- [ ] Receive error response when printer disconnected
- [ ] Handle malformed requests
- [ ] Handle concurrent requests
- [ ] Print queue processes in order

### 8. Architecture Testing

#### ARM64 (aarch64)
- [ ] APK contains arm64-v8a library
- [ ] App runs on ARM64 device
- [ ] Rust agent loads correctly
- [ ] All features work

#### ARMv7 (armv7)
- [ ] APK contains armeabi-v7a library
- [ ] App runs on ARMv7 device
- [ ] Rust agent loads correctly
- [ ] All features work

### 9. Performance Testing

- [ ] App starts in < 3 seconds
- [ ] Print request latency < 500ms
- [ ] Memory usage < 50MB when idle
- [ ] No memory leaks after 100 print jobs
- [ ] CPU usage < 5% when idle
- [ ] Battery drain is acceptable

### 10. Stability Testing

- [ ] App runs for 24 hours without crash
- [ ] Can handle 1000+ print jobs
- [ ] Survives device sleep/wake cycles
- [ ] Survives low memory conditions
- [ ] Survives network changes
- [ ] Survives Bluetooth on/off cycles

## Automated Testing

### Unit Tests

```bash
# Run all unit tests
./gradlew test

# Run specific test class
./gradlew test --tests PermissionManagerTest

# Run with coverage
./gradlew testDebugUnitTest jacocoTestReport
```

### Instrumentation Tests

```bash
# Run all instrumentation tests
./gradlew connectedAndroidTest

# Run specific test
./gradlew connectedAndroidTest -Pandroid.testInstrumentationRunnerArguments.class=com.wms.pda.printAgent.EndToEndPrintFlowTest
```

### Rust Tests

```bash
cd rust-agent

# Run all tests
cargo test

# Run specific test
cargo test bluetooth_manager

# Run with output
cargo test -- --nocapture
```

## Manual Testing Procedures

### Test 1: Basic Print Flow

1. Install and launch app
2. Grant all permissions
3. Pair Bluetooth printer in Android settings
4. Configure printer MAC address in app
5. Open browser DevTools (if testing from web)
6. Send print request:
   ```javascript
   fetch('http://127.0.0.1:3100/print', {
     method: 'POST',
     headers: { 'Content-Type': 'application/json' },
     body: JSON.stringify({
       command: '^XA^FO50,50^ADN,36,20^FDTest Print^FS^XZ'
     })
   })
   ```
7. Verify printer prints label
8. Check response is success

### Test 2: Connection Recovery

1. Start app with printer connected
2. Send successful print request
3. Turn off printer
4. Send print request (should fail)
5. Turn on printer
6. Wait for auto-reconnect
7. Send print request (should succeed)

### Test 3: Service Persistence

1. Launch app
2. Verify service notification appears
3. Press Home button
4. Open recent apps and swipe away app
5. Check notification still present
6. Send print request (should still work)

### Test 4: Permission Handling

1. Uninstall app
2. Install app
3. Launch app
4. Deny Bluetooth permissions
5. Verify error message shown
6. Go to app settings
7. Grant permissions
8. Return to app
9. Verify app now works

## Debugging

### View Logs

```bash
# View all app logs
adb logcat | grep "com.wms.pda.printAgent"

# View Rust agent logs
adb logcat | grep "rust_agent"

# Clear logs and start fresh
adb logcat -c
adb logcat

# Save logs to file
adb logcat > app-logs.txt
```

### Inspect APK

```bash
# List APK contents
unzip -l app-debug.apk

# Extract APK
unzip app-debug.apk -d extracted/

# Check native libraries
ls extracted/lib/

# Verify architectures
ls extracted/lib/arm64-v8a/
ls extracted/lib/armeabi-v7a/
```

### Check App Info

```bash
# Get app info
adb shell dumpsys package com.wms.pda.printAgent

# Check running services
adb shell dumpsys activity services com.wms.pda.printAgent

# Check memory usage
adb shell dumpsys meminfo com.wms.pda.printAgent

# Check battery usage
adb shell dumpsys batterystats com.wms.pda.printAgent
```

### Network Testing

```bash
# Check if port 3100 is listening
adb shell netstat -an | grep 3100

# Test HTTP endpoint from device
adb shell curl http://127.0.0.1:3100/health

# Test from computer (requires port forwarding)
adb forward tcp:3100 tcp:3100
curl http://127.0.0.1:3100/health
```

## Test Devices

### Recommended Test Devices

#### Minimum Spec (Android 8.0)
- Android 8.0 (API 26)
- 2GB RAM
- ARMv7 or ARM64 processor
- Bluetooth 4.0+

#### Target Spec (Android 12+)
- Android 12+ (API 31+)
- 4GB RAM
- ARM64 processor
- Bluetooth 5.0+

### Emulator Testing

Note: Bluetooth functionality cannot be fully tested in emulators.

```bash
# Create emulator
avdmanager create avd -n test_device -k "system-images;android-31;google_apis;x86_64"

# Start emulator
emulator -avd test_device

# Install APK
adb install app-debug.apk
```

## Continuous Integration

### GitHub Actions Example

```yaml
name: Android CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Set up JDK 17
        uses: actions/setup-java@v3
        with:
          java-version: '17'
          distribution: 'temurin'
      
      - name: Run unit tests
        run: ./gradlew test
      
      - name: Build debug APK
        run: ./gradlew assembleDebug
      
      - name: Upload APK
        uses: actions/upload-artifact@v3
        with:
          name: app-debug
          path: app/build/outputs/apk/debug/app-debug.apk
```

## Troubleshooting

### App Crashes on Launch

1. Check logs: `adb logcat`
2. Verify permissions in AndroidManifest.xml
3. Check if Rust library is included in APK
4. Verify minimum SDK version

### Bluetooth Not Working

1. Check Bluetooth permissions granted
2. Verify printer is paired in Android settings
3. Check printer MAC address in config
4. Verify printer supports SPP profile
5. Check logs for connection errors

### Print Requests Fail

1. Verify Rust agent is running: `adb shell ps | grep rust`
2. Check port 3100 is listening: `adb shell netstat -an | grep 3100`
3. Test health endpoint: `curl http://127.0.0.1:3100/health`
4. Check Bluetooth connection status
5. Verify printer is powered on

### Service Stops Running

1. Check battery optimization settings
2. Verify foreground notification is shown
3. Check if device manufacturer has aggressive battery saving
4. Review service lifecycle logs
5. Ensure START_STICKY is used

## Reporting Issues

When reporting issues, include:

1. Device model and Android version
2. APK version and build type (debug/release)
3. Steps to reproduce
4. Expected vs actual behavior
5. Relevant logs from `adb logcat`
6. Screenshots if applicable

## References

- [Android Testing Documentation](https://developer.android.com/training/testing)
- [ADB Documentation](https://developer.android.com/studio/command-line/adb)
- [Bluetooth Testing Guide](https://developer.android.com/guide/topics/connectivity/bluetooth/testing)
