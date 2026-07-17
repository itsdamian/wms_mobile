# Configuration Management System

## Overview

The configuration management system provides a centralized way to manage application settings for both Android and Rust components. It supports hot-reloading of configuration changes without requiring application restart.

## Configuration File Structure

The configuration is stored in JSON format at `<app_data_dir>/config.json`:

```json
{
  "wms_frontend_url": "https://wms.example.com",
  "rust_agent_port": 3100,
  "bluetooth_device_mac": "00:11:22:33:44:55",
  "auto_reconnect": true,
  "max_reconnect_attempts": 5,
  "log_level": "info",
  "request_timeout_secs": 3
}
```

### Configuration Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `wms_frontend_url` | String | `"https://wms.example.com"` | URL of the WMS frontend application |
| `rust_agent_port` | Integer | `3100` | Port number for the Rust HTTP server |
| `bluetooth_device_mac` | String (optional) | `null` | MAC address of the Bluetooth printer device |
| `auto_reconnect` | Boolean | `true` | Enable automatic reconnection on Bluetooth disconnect |
| `max_reconnect_attempts` | Integer | `5` | Maximum number of reconnection attempts |
| `log_level` | String | `"info"` | Logging level (trace, debug, info, warn, error) |
| `request_timeout_secs` | Integer | `3` | HTTP request timeout in seconds |

## Android ConfigManager

### Usage

```kotlin
val configManager = ConfigManager(context)

// Load configuration
val config = configManager.loadConfig()
println("WMS URL: ${config.wmsFrontendUrl}")

// Update Bluetooth MAC address
configManager.updateBluetoothMac("AA:BB:CC:DD:EE:FF")

// Save configuration
val newConfig = config.copy(rustAgentPort = 4000)
configManager.saveConfig(newConfig)

// Get config file path (for passing to Rust)
val configPath = configManager.getConfigFilePath()
```

### API Reference

#### `loadConfig(): Config`
Loads configuration from file. Returns default configuration if file doesn't exist or is invalid.

#### `saveConfig(config: Config): Boolean`
Saves configuration to file. Returns `true` on success, `false` on failure.

#### `updateBluetoothMac(mac: String): Boolean`
Updates the Bluetooth device MAC address. Returns `true` on success.

#### `getConfigFilePath(): String`
Returns the absolute path to the configuration file.

#### `configExists(): Boolean`
Checks if the configuration file exists.

#### `deleteConfig(): Boolean`
Deletes the configuration file. Returns `true` on success.

## Rust ConfigManager

### Usage

```rust
use crate::config::ConfigManager;
use std::time::Duration;

// Create config manager with file path
let config_manager = ConfigManager::new("/path/to/config.json");

// Get current configuration
let config = config_manager.get_config();
println!("Bluetooth MAC: {:?}", config.bluetooth_device_mac);

// Update Bluetooth MAC
config_manager.update_bluetooth_mac("AA:BB:CC:DD:EE:FF".to_string());

// Save configuration
config_manager.save_config().unwrap();

// Start hot-reload monitor (checks every 5 seconds)
config_manager.start_hot_reload_monitor(Duration::from_secs(5));
```

### API Reference

#### `new<P: AsRef<Path>>(config_path: P) -> Self`
Creates a new ConfigManager with the specified config file path. Loads initial configuration from file or uses defaults.

#### `get_config() -> Config`
Returns a clone of the current configuration.

#### `reload_if_changed() -> bool`
Reloads configuration from file if it has been modified. Returns `true` if reloaded, `false` otherwise.

#### `save_config() -> Result<(), Box<dyn std::error::Error>>`
Saves the current configuration to file.

#### `update_bluetooth_mac(mac: String)`
Updates the Bluetooth device MAC address in memory.

#### `start_hot_reload_monitor(check_interval: Duration) -> JoinHandle<()>`
Starts a background thread that monitors the config file for changes and automatically reloads.

## Hot-Reload Feature

The Rust ConfigManager supports hot-reloading of configuration changes:

1. The `start_hot_reload_monitor` method starts a background thread
2. The thread periodically checks if the config file has been modified
3. If modified, it automatically reloads the configuration
4. The new configuration is applied without restarting the application

### Example

```rust
// Start monitoring with 5-second interval
let handle = config_manager.start_hot_reload_monitor(Duration::from_secs(5));

// Config changes will be automatically detected and applied
// The monitor runs in the background until the application exits
```

## Integration with Server

The Rust HTTP server automatically loads configuration on startup:

```rust
pub fn start_server(port: u16, config_path: String) -> io::Result<()> {
    // Load configuration if path is provided
    let config_manager = if !config_path.is_empty() {
        Some(Arc::new(ConfigManager::new(&config_path)))
    } else {
        None
    };
    
    // Start hot-reload monitor
    if let Some(ref cm) = config_manager {
        cm.start_hot_reload_monitor(Duration::from_secs(5));
    }
    
    // Use Bluetooth MAC from config
    let bt_mac = config_manager
        .as_ref()
        .and_then(|cm| cm.get_config().bluetooth_device_mac);
    
    // Create Bluetooth manager with configured device
    let bt_manager = if let Some(mac) = bt_mac {
        Arc::new(BluetoothManager::with_device(mac))
    } else {
        Arc::new(BluetoothManager::new())
    };
    
    // ... rest of server setup
}
```

## Testing

### Rust Tests

Run configuration tests:
```bash
cargo test --manifest-path rust-agent/Cargo.toml config
```

### Android Tests

Run ConfigManager tests:
```bash
./gradlew test --tests ConfigManagerTest
```

## Example Configuration File

A sample configuration file is provided at `config.example.json`:

```json
{
  "wms_frontend_url": "https://wms.example.com",
  "rust_agent_port": 3100,
  "bluetooth_device_mac": "00:11:22:33:44:55",
  "auto_reconnect": true,
  "max_reconnect_attempts": 5,
  "log_level": "info",
  "request_timeout_secs": 3
}
```

Copy this file to your application's data directory and modify as needed.

## Requirements Satisfied

This implementation satisfies the following requirements:

- **Requirement 3.1**: Bluetooth device MAC address configuration and loading
- **Requirement 7.1**: Configuration management for logging and error handling settings

## Notes

- Configuration changes are automatically detected and applied in the Rust agent (hot-reload)
- Android ConfigManager provides thread-safe access to configuration
- Invalid JSON in config file falls back to default values
- Missing fields in config file use default values
- Configuration file is created automatically with defaults if it doesn't exist
