# API Documentation

## Overview

The PDA Local Print Agent exposes a simple HTTP API on `http://127.0.0.1:3100` for local print operations. The API is designed to be called from the WebView frontend and only accepts connections from localhost for security.

## Base URL

```
http://127.0.0.1:3100
```

**Security Note**: The server only accepts connections from localhost (127.0.0.1). Any requests from other IP addresses will be rejected with a 403 Forbidden response.

## Endpoints

### Health Check

Check if the Rust agent is running and responsive.

**Endpoint**: `GET /health`

**Request**: No parameters required

**Response**: 200 OK

```json
{
  "status": "ok",
  "timestamp": 1708704000
}
```

**Example**:
```javascript
fetch('http://127.0.0.1:3100/health')
  .then(response => response.json())
  .then(data => console.log('Agent status:', data.status));
```

---

### Print Label

Send a print command to the connected Bluetooth label printer.

**Endpoint**: `POST /print`

**Content-Type**: `application/json`

#### Request Body

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `command` | String | Yes | ZPL or TSPL print command |
| `printer_id` | String | No | Bluetooth device MAC address (optional, uses configured device if omitted) |
| `priority` | String | No | Print priority: "normal" (default), "high", "low" |

**Example Request**:
```json
{
  "command": "^XA^FO50,50^ADN,36,20^FDHello World^FS^XZ",
  "printer_id": "00:11:22:33:44:55",
  "priority": "normal"
}
```

#### Response - Success

**Status**: 200 OK

```json
{
  "success": true,
  "message": "Print job sent successfully",
  "timestamp": 1708704000,
  "job_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

| Field | Type | Description |
|-------|------|-------------|
| `success` | Boolean | Always `true` for successful requests |
| `message` | String | Human-readable success message |
| `timestamp` | Integer | Unix timestamp when the job was processed |
| `job_id` | String | Unique identifier for the print job (UUID v4) |

#### Response - Error

**Status**: 400 Bad Request (invalid request)

```json
{
  "success": false,
  "message": "Empty command",
  "error_code": "INVALID_REQUEST",
  "timestamp": 1708704000
}
```

**Status**: 503 Service Unavailable (Bluetooth issue)

```json
{
  "success": false,
  "message": "Bluetooth connection unavailable",
  "error_code": "BT_DISCONNECTED",
  "timestamp": 1708704000,
  "retry_after": 5
}
```

**Status**: 403 Forbidden (non-localhost request)

```json
{
  "success": false,
  "message": "Access denied: Only localhost allowed",
  "error_code": "FORBIDDEN",
  "timestamp": 1708704000
}
```

| Field | Type | Description |
|-------|------|-------------|
| `success` | Boolean | Always `false` for errors |
| `message` | String | Human-readable error message |
| `error_code` | String | Machine-readable error code (see Error Codes section) |
| `timestamp` | Integer | Unix timestamp when the error occurred |
| `retry_after` | Integer | (Optional) Suggested retry delay in seconds |

## Error Codes

### Client Errors (4xx)

| Code | HTTP Status | Description | Retry? |
|------|-------------|-------------|--------|
| `INVALID_REQUEST` | 400 | Missing or invalid request fields | No |
| `EMPTY_COMMAND` | 400 | Print command is empty | No |
| `INVALID_JSON` | 400 | Request body is not valid JSON | No |
| `FORBIDDEN` | 403 | Request not from localhost | No |
| `NOT_FOUND` | 404 | Invalid endpoint | No |

### Server Errors (5xx)

| Code | HTTP Status | Description | Retry? |
|------|-------------|-------------|--------|
| `BT_DISCONNECTED` | 503 | Bluetooth connection lost | Yes, after delay |
| `BT_DEVICE_NOT_FOUND` | 503 | Bluetooth device not found | Yes, after pairing |
| `BT_PERMISSION_DENIED` | 503 | Missing Bluetooth permissions | No, grant permissions |
| `BT_SEND_FAILED` | 503 | Failed to send command to printer | Yes |
| `INTERNAL_ERROR` | 500 | Unexpected server error | Yes, after delay |

## Usage Examples

### JavaScript (Fetch API)

```javascript
async function printLabel(zplCommand) {
  try {
    const response = await fetch('http://127.0.0.1:3100/print', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        command: zplCommand,
        priority: 'normal'
      })
    });

    const result = await response.json();
    
    if (result.success) {
      console.log('Print successful:', result.job_id);
      return result.job_id;
    } else {
      console.error('Print failed:', result.message);
      throw new Error(result.message);
    }
  } catch (error) {
    console.error('Network error:', error);
    throw error;
  }
}

// Usage
const zpl = '^XA^FO50,50^ADN,36,20^FDTest Label^FS^XZ';
printLabel(zpl)
  .then(jobId => console.log('Job ID:', jobId))
  .catch(error => console.error('Failed:', error));
```

### JavaScript with Retry Logic

```javascript
async function printLabelWithRetry(zplCommand, maxRetries = 3) {
  for (let attempt = 1; attempt <= maxRetries; attempt++) {
    try {
      const response = await fetch('http://127.0.0.1:3100/print', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ command: zplCommand })
      });

      const result = await response.json();
      
      if (result.success) {
        return result.job_id;
      }
      
      // Check if we should retry
      if (response.status === 503 && attempt < maxRetries) {
        const delay = result.retry_after || 2;
        console.log(`Retry ${attempt}/${maxRetries} after ${delay}s...`);
        await new Promise(resolve => setTimeout(resolve, delay * 1000));
        continue;
      }
      
      throw new Error(result.message);
    } catch (error) {
      if (attempt === maxRetries) throw error;
      await new Promise(resolve => setTimeout(resolve, 2000));
    }
  }
}
```

### Vue 3 Composition API

```vue
<script setup>
import { ref } from 'vue';

const isPrinting = ref(false);
const lastError = ref(null);

async function printLabel(command) {
  isPrinting.value = true;
  lastError.value = null;
  
  try {
    const response = await fetch('http://127.0.0.1:3100/print', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ command })
    });
    
    const result = await response.json();
    
    if (!result.success) {
      lastError.value = result.message;
      return false;
    }
    
    return true;
  } catch (error) {
    lastError.value = 'Network error: ' + error.message;
    return false;
  } finally {
    isPrinting.value = false;
  }
}
</script>

<template>
  <button @click="printLabel(zplCommand)" :disabled="isPrinting">
    {{ isPrinting ? 'Printing...' : 'Print Label' }}
  </button>
  <div v-if="lastError" class="error">{{ lastError }}</div>
</template>
```

## Print Command Formats

### ZPL (Zebra Programming Language)

Used by Zebra printers. Commands start with `^XA` and end with `^XZ`.

**Example**:
```
^XA
^FO50,50^ADN,36,20^FDHello World^FS
^FO50,100^BY2^BCN,100,Y,N,N^FD123456^FS
^XZ
```

### TSPL (TSC Printer Language)

Used by TSC printers. Commands are line-based.

**Example**:
```
SIZE 100 mm, 50 mm
GAP 3 mm, 0 mm
DIRECTION 1
CLS
TEXT 50,50,"3",0,1,1,"Hello World"
BARCODE 50,100,"128",100,1,0,2,2,"123456"
PRINT 1
```

## Performance Considerations

- **Latency**: Typical print request latency is < 500ms when Bluetooth is connected
- **Timeout**: Requests timeout after 3 seconds (configurable)
- **Queue**: Multiple concurrent requests are queued and processed sequentially
- **Rate Limiting**: No explicit rate limiting, but sequential processing prevents overload

## Best Practices

1. **Always check the response**: Don't assume success, always check `result.success`
2. **Implement retry logic**: Handle 503 errors with exponential backoff
3. **Validate commands**: Ensure ZPL/TSPL commands are valid before sending
4. **Handle errors gracefully**: Show user-friendly error messages
5. **Check health endpoint**: Verify agent is running before sending print jobs
6. **Use job_id for tracking**: Store job_id for debugging and audit trails

## Troubleshooting

### "Failed to fetch" or Network Error

**Cause**: Rust agent is not running or not listening on port 3100

**Solution**:
1. Check if the foreground service is running
2. Verify the agent process is active: `adb shell ps | grep rust_agent`
3. Check logs: `adb logcat | grep RustAgent`

### 403 Forbidden

**Cause**: Request is not coming from localhost

**Solution**:
- Ensure you're using `127.0.0.1:3100`, not `localhost:3100` or device IP
- Check WebView configuration allows localhost access

### 503 Service Unavailable with BT_DISCONNECTED

**Cause**: Bluetooth connection to printer is lost

**Solution**:
1. Check if printer is powered on
2. Verify Bluetooth is enabled on device
3. Wait for automatic reconnection (up to 5 attempts)
4. Re-pair the printer if necessary

### 400 Bad Request with EMPTY_COMMAND

**Cause**: Print command is empty or missing

**Solution**:
- Ensure `command` field is present and non-empty in request body
- Validate ZPL/TSPL command before sending

## Security

### Localhost-Only Access

The API only accepts connections from `127.0.0.1`. This prevents:
- External network access to the print API
- Unauthorized print commands from other apps
- Network-based attacks

### No Authentication Required

Since the API is localhost-only and runs within the app's context, no additional authentication is needed. The Android app's sandbox provides security isolation.

### HTTPS Frontend with HTTP Agent

The WMS frontend uses HTTPS, but communicates with the local agent via HTTP. This is secure because:
1. Communication never leaves the device
2. Android WebView allows Mixed Content for localhost
3. The agent only accepts localhost connections

## Requirements Satisfied

This API implementation satisfies the following requirements:

- **Requirement 2.1**: HTTP server listening on 127.0.0.1:3100
- **Requirement 2.2**: POST /print endpoint parsing ZPL/TSPL commands
- **Requirement 2.3**: Bluetooth SPP transmission
- **Requirement 2.4**: HTTP 200 success responses
- **Requirement 2.5**: Appropriate HTTP error codes
- **Requirement 2.6**: Localhost-only security
- **Requirement 2.7**: Request validation
- **Requirement 6.1-6.7**: Print request handling and feedback

## Version History

| Version | Date | Changes |
|---------|------|---------|
| 1.0.0   | 2026-02-25 | Initial API documentation |

---

For more information, see:
- [Configuration Guide](configuration.md)
- [Troubleshooting Guide](troubleshooting.md)
- [Testing Guide](testing-guide.md)
