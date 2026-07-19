// Bluetooth Manager module
use std::sync::{Arc, Mutex, OnceLock};
use std::fmt;

// Global JavaVM instance for JNI calls
#[cfg(target_os = "android")]
static JAVA_VM: OnceLock<jni::JavaVM> = OnceLock::new();

/// Initialize the JavaVM for JNI calls
/// This should be called when the Rust library is loaded
#[cfg(target_os = "android")]
pub fn init_java_vm(vm: jni::JavaVM) {
    JAVA_VM.set(vm).ok();
    log::info!("JavaVM initialized for Bluetooth JNI calls");
}

/// Maximum number of reconnection attempts before giving up
pub const MAX_RECONNECT_ATTEMPTS: u32 = 5;

/// Bluetooth connection errors
#[derive(Debug, Clone, PartialEq)]
pub enum BluetoothError {
    /// Connection is not established
    NotConnected,
    /// Device not found or not paired
    DeviceNotFound,
    /// Failed to send data
    SendFailed(String),
    /// Maximum reconnection attempts exceeded
    MaxRetriesExceeded,
    /// Permission denied
    PermissionDenied,
    /// Invalid device address
    InvalidAddress(String),
    /// JNI error
    JniError(String),
    /// Other errors
    Other(String),
}

impl fmt::Display for BluetoothError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BluetoothError::NotConnected => write!(f, "Bluetooth not connected"),
            BluetoothError::DeviceNotFound => write!(f, "Bluetooth device not found"),
            BluetoothError::SendFailed(msg) => write!(f, "Failed to send data: {}", msg),
            BluetoothError::MaxRetriesExceeded => write!(f, "Maximum reconnection attempts exceeded"),
            BluetoothError::PermissionDenied => write!(f, "Bluetooth permission denied"),
            BluetoothError::InvalidAddress(addr) => write!(f, "Invalid device address: {}", addr),
            BluetoothError::JniError(msg) => write!(f, "JNI error: {}", msg),
            BluetoothError::Other(msg) => write!(f, "Bluetooth error: {}", msg),
        }
    }
}

impl std::error::Error for BluetoothError {}

/// SPP UUID for Bluetooth Serial Port Profile
pub const SPP_UUID: &str = "00001101-0000-1000-8000-00805F9B34FB";

/// Bluetooth connection state
#[derive(Debug, Clone)]
pub struct BluetoothConnection {
    device_address: String,
    connected: bool,
}

impl BluetoothConnection {
    /// Create a new connection (placeholder for JNI implementation)
    pub fn new(device_address: String) -> Self {
        Self {
            device_address,
            connected: false,
        }
    }

    /// Connect to a Bluetooth device using SPP
    #[cfg(target_os = "android")]
    pub async fn connect(device_address: &str) -> Result<Self, BluetoothError> {
        log::info!("Attempting to connect to Bluetooth device: {}", device_address);

        // Validate MAC address format
        if !Self::is_valid_mac_address(device_address) {
            return Err(BluetoothError::InvalidAddress(device_address.to_string()));
        }

        // Call JNI bridge to connect
        match Self::jni_connect(device_address) {
            Ok(success) => {
                if success {
                    log::info!("Bluetooth connection established to {}", device_address);
                    Ok(Self {
                        device_address: device_address.to_string(),
                        connected: true,
                    })
                } else {
                    log::error!("JNI connect returned false");
                    Err(BluetoothError::DeviceNotFound)
                }
            }
            Err(e) => {
                log::error!("JNI connect error: {}", e);
                Err(BluetoothError::JniError(e))
            }
        }
    }
    
    /// JNI call to connect to Bluetooth device
    #[cfg(target_os = "android")]
    fn jni_connect(device_address: &str) -> Result<bool, String> {
        use jni::objects::{JObject, JValue};
        
        let vm = match Self::get_java_vm() {
            Some(vm) => vm,
            None => return Err("JavaVM not initialized".to_string()),
        };
        
        let mut env = vm.attach_current_thread()
            .map_err(|e| format!("Failed to attach thread: {}", e))?;

        let bridge_class = env.find_class("com/wms/pda/printAgent/BluetoothJniBridge")
            .map_err(|e| format!("Failed to find BluetoothJniBridge class: {}", e))?;

        let address_jstring = env.new_string(device_address)
            .map_err(|e| format!("Failed to create Java string: {}", e))?;
        
        let result = env.call_static_method(
            bridge_class,
            "connect",
            "(Ljava/lang/String;)Z",
            &[JValue::Object(&JObject::from(address_jstring))]
        ).map_err(|e| format!("Failed to call connect method: {}", e))?;
        
        let success = result.z()
            .map_err(|e| format!("Failed to extract boolean result: {}", e))?;
        
        Ok(success)
    }

    /// Connect to a Bluetooth device (non-Android stub)
    #[cfg(not(target_os = "android"))]
    pub async fn connect(device_address: &str) -> Result<Self, BluetoothError> {
        log::warn!("Bluetooth connection not supported on non-Android platforms");
        
        if !Self::is_valid_mac_address(device_address) {
            return Err(BluetoothError::InvalidAddress(device_address.to_string()));
        }

        // For testing purposes on non-Android platforms
        Ok(Self {
            device_address: device_address.to_string(),
            connected: true,
        })
    }

    /// Validate MAC address format (XX:XX:XX:XX:XX:XX)
    fn is_valid_mac_address(address: &str) -> bool {
        if address.len() != 17 {
            return false;
        }

        let parts: Vec<&str> = address.split(':').collect();
        if parts.len() != 6 {
            return false;
        }

        parts.iter().all(|part| {
            part.len() == 2 && part.chars().all(|c| c.is_ascii_hexdigit())
        })
    }

    /// Check if the connection is active
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Get the device address
    pub fn device_address(&self) -> &str {
        &self.device_address
    }

    /// Disconnect the Bluetooth connection
    pub fn disconnect(&mut self) {
        if self.connected {
            log::info!("Disconnecting from Bluetooth device: {}", self.device_address);
            self.connected = false;
            // TODO: Implement actual JNI disconnect logic
        }
    }

    /// Write data to the Bluetooth connection
    #[cfg(target_os = "android")]
    pub async fn write(&self, data: &[u8]) -> Result<(), BluetoothError> {
        if !self.connected {
            return Err(BluetoothError::NotConnected);
        }

        if data.is_empty() {
            return Err(BluetoothError::SendFailed("Empty data".to_string()));
        }

        log::debug!("Writing {} bytes to Bluetooth device", data.len());

        // Call JNI bridge to write data
        match Self::jni_write(data) {
            Ok(success) => {
                if success {
                    log::debug!("Successfully wrote {} bytes", data.len());
                    Ok(())
                } else {
                    log::error!("JNI write returned false");
                    Err(BluetoothError::SendFailed("JNI write failed".to_string()))
                }
            }
            Err(e) => {
                log::error!("JNI write error: {}", e);
                Err(BluetoothError::JniError(e))
            }
        }
    }
    
    /// JNI call to write data
    #[cfg(target_os = "android")]
    fn jni_write(data: &[u8]) -> Result<bool, String> {
        use jni::objects::{JObject, JValue};
        
        // Get the JavaVM instance (this should be set during library initialization)
        let vm = match Self::get_java_vm() {
            Some(vm) => vm,
            None => return Err("JavaVM not initialized".to_string()),
        };
        
        let mut env = vm.attach_current_thread()
            .map_err(|e| format!("Failed to attach thread: {}", e))?;

        // Find the BluetoothJniBridge class
        let bridge_class = env.find_class("com/wms/pda/printAgent/BluetoothJniBridge")
            .map_err(|e| format!("Failed to find BluetoothJniBridge class: {}", e))?;
        
        // Convert Rust byte array to Java byte array
        let java_byte_array = env.byte_array_from_slice(data)
            .map_err(|e| format!("Failed to create Java byte array: {}", e))?;
        
        // Call the static write method
        let result = env.call_static_method(
            bridge_class,
            "write",
            "([B)Z",
            &[JValue::Object(&JObject::from(java_byte_array))]
        ).map_err(|e| format!("Failed to call write method: {}", e))?;
        
        // Extract boolean result
        let success = result.z()
            .map_err(|e| format!("Failed to extract boolean result: {}", e))?;
        
        Ok(success)
    }
    
    /// Get the JavaVM instance (placeholder - should be set during initialization)
    #[cfg(target_os = "android")]
    fn get_java_vm() -> Option<&'static jni::JavaVM> {
        // This should be initialized when the Rust library is loaded
        // For now, return None - this will be implemented in the library initialization
        JAVA_VM.get()
    }

    /// Write data to the Bluetooth connection (non-Android stub)
    #[cfg(not(target_os = "android"))]
    pub async fn write(&self, data: &[u8]) -> Result<(), BluetoothError> {
        if !self.connected {
            return Err(BluetoothError::NotConnected);
        }

        if data.is_empty() {
            return Err(BluetoothError::SendFailed("Empty data".to_string()));
        }

        log::debug!("Simulated write of {} bytes", data.len());
        Ok(())
    }
}

/// Configuration for Bluetooth Manager
#[derive(Debug, Clone)]
pub struct BluetoothConfig {
    /// MAC address of the Bluetooth device
    pub device_address: String,
    /// Enable auto-reconnect
    pub auto_reconnect: bool,
    /// Maximum reconnection attempts
    pub max_reconnect_attempts: u32,
}

impl Default for BluetoothConfig {
    fn default() -> Self {
        Self {
            device_address: String::new(),
            auto_reconnect: true,
            max_reconnect_attempts: MAX_RECONNECT_ATTEMPTS,
        }
    }
}

impl BluetoothConfig {
    /// Load configuration from environment or default values
    pub fn load() -> Self {
        let device_address = std::env::var("BT_DEVICE_ADDRESS")
            .unwrap_or_else(|_| String::new());
        
        let auto_reconnect = std::env::var("BT_AUTO_RECONNECT")
            .unwrap_or_else(|_| "true".to_string())
            .parse()
            .unwrap_or(true);
        
        let max_reconnect_attempts = std::env::var("BT_MAX_RECONNECT_ATTEMPTS")
            .unwrap_or_else(|_| MAX_RECONNECT_ATTEMPTS.to_string())
            .parse()
            .unwrap_or(MAX_RECONNECT_ATTEMPTS);

        log::info!("Loaded Bluetooth config: device_address={}, auto_reconnect={}, max_attempts={}", 
                   if device_address.is_empty() { "<not set>" } else { &device_address },
                   auto_reconnect,
                   max_reconnect_attempts);

        Self {
            device_address,
            auto_reconnect,
            max_reconnect_attempts,
        }
    }

    /// Create a new config with a specific device address
    pub fn with_device(device_address: String) -> Self {
        Self {
            device_address,
            ..Default::default()
        }
    }
}

/// Bluetooth Manager for handling printer connections
pub struct BluetoothManager {
    connection: Arc<Mutex<Option<BluetoothConnection>>>,
    config: BluetoothConfig,
    // When set, the MAC address is re-read from the (hot-reloading) config
    // manager on every connection attempt instead of using the value the
    // manager was constructed with, so config.json edits take effect without
    // an app restart.
    config_manager: Option<Arc<crate::config::ConfigManager>>,
    reconnect_attempts: Arc<Mutex<u32>>,
}

impl BluetoothManager {
    /// Create a new Bluetooth Manager with default configuration
    pub fn new() -> Self {
        let config = BluetoothConfig::load();
        Self::with_config(config)
    }

    /// Create a new Bluetooth Manager with custom configuration
    pub fn with_config(config: BluetoothConfig) -> Self {
        log::info!("Initializing Bluetooth Manager");

        if config.device_address.is_empty() {
            log::warn!("No device address configured. Connection will fail until address is set.");
        }

        Self {
            connection: Arc::new(Mutex::new(None)),
            config,
            config_manager: None,
            reconnect_attempts: Arc::new(Mutex::new(0)),
        }
    }

    /// Create a new Bluetooth Manager with a specific device address
    pub fn with_device(device_address: String) -> Self {
        let config = BluetoothConfig::with_device(device_address);
        Self::with_config(config)
    }

    /// Create a new Bluetooth Manager backed by a hot-reloading config manager.
    /// The device MAC address is re-read from the config manager on every
    /// (re)connection attempt, so updates to config.json take effect live.
    pub fn with_config_manager(config_manager: Arc<crate::config::ConfigManager>) -> Self {
        let mut manager = Self::with_config(BluetoothConfig::default());
        manager.config_manager = Some(config_manager);
        manager
    }

    /// Get the current device address, preferring the live value from the
    /// config manager (if any) over the address the manager was built with.
    pub fn device_address(&self) -> String {
        self.current_device_address()
    }

    fn current_device_address(&self) -> String {
        if let Some(cm) = &self.config_manager {
            if let Some(mac) = cm.get_config().bluetooth_device_mac {
                return mac;
            }
        }
        self.config.device_address.clone()
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.connection
            .lock()
            .unwrap()
            .as_ref()
            .map(|c| c.is_connected())
            .unwrap_or(false)
    }

    /// Get the number of reconnection attempts
    pub fn reconnect_attempts(&self) -> u32 {
        *self.reconnect_attempts.lock().unwrap()
    }

    /// Reset reconnection attempts counter
    pub fn reset_reconnect_attempts(&self) {
        *self.reconnect_attempts.lock().unwrap() = 0;
    }

    /// Send a command to the connected Bluetooth device
    pub async fn send_command(&self, command: &str) -> Result<(), BluetoothError> {
        log::info!("Sending command to Bluetooth device, length: {} bytes", command.len());

        // Check if we have a connection and get a reference to it
        let conn_ref = {
            let conn_guard = self.connection.lock().unwrap();
            match conn_guard.as_ref() {
                Some(conn) if conn.is_connected() => {
                    // Clone the connection info we need
                    Some(conn.clone())
                }
                _ => None
            }
        }; // Lock is released here

        match conn_ref {
            Some(conn) => {
                // Now we can call write without holding the lock
                match conn.write(command.as_bytes()).await {
                    Ok(_) => {
                        log::info!("Command sent successfully");
                        self.reset_reconnect_attempts();
                        Ok(())
                    }
                    Err(e) => {
                        log::error!("Failed to send command: {}", e);
                        Err(e)
                    }
                }
            }
            None => {
                log::warn!("Cannot send command: not connected");
                Err(BluetoothError::NotConnected)
            }
        }
    }

    /// Attempt to reconnect to the Bluetooth device with exponential backoff
    pub async fn reconnect(&self) -> Result<(), BluetoothError> {
        let current_attempt = {
            let mut attempts = self.reconnect_attempts.lock().unwrap();
            
            if *attempts >= self.config.max_reconnect_attempts {
                log::error!("Maximum reconnection attempts ({}) exceeded", self.config.max_reconnect_attempts);
                return Err(BluetoothError::MaxRetriesExceeded);
            }

            *attempts += 1;
            *attempts
        }; // Lock is dropped here

        // Calculate exponential backoff: 2^attempt seconds
        let backoff_secs = 2u64.pow(current_attempt);
        let backoff = tokio::time::Duration::from_secs(backoff_secs);
        
        log::info!(
            "Attempting reconnect #{}/{}, waiting {:?}",
            current_attempt,
            self.config.max_reconnect_attempts,
            backoff
        );
        
        tokio::time::sleep(backoff).await;

        // Re-read the device address in case config.json was updated since
        // the manager was created or since the last reconnect attempt.
        let device_address = self.current_device_address();

        // Check if device address is configured
        if device_address.is_empty() {
            log::error!("Cannot reconnect: no device address configured");
            return Err(BluetoothError::DeviceNotFound);
        }

        // Attempt to establish new connection
        match BluetoothConnection::connect(&device_address).await {
            Ok(new_conn) => {
                log::info!("Reconnection successful");
                *self.connection.lock().unwrap() = Some(new_conn);
                self.reset_reconnect_attempts();
                Ok(())
            }
            Err(e) => {
                log::error!("Reconnection attempt #{} failed: {}", current_attempt, e);
                Err(e)
            }
        }
    }

    /// Start a background task to monitor connection health
    pub fn start_connection_monitor(self: Arc<Self>) {
        log::info!("Starting connection monitor");
        
        tokio::spawn(async move {
            let check_interval = tokio::time::Duration::from_secs(5);
            
            loop {
                tokio::time::sleep(check_interval).await;
                
                let is_connected = {
                    let conn_guard = self.connection.lock().unwrap();
                    conn_guard
                        .as_ref()
                        .map(|c| c.is_connected())
                        .unwrap_or(false)
                };
                
                if !is_connected {
                    log::warn!("Connection lost, attempting reconnect");
                    
                    if self.config.auto_reconnect {
                        match self.reconnect().await {
                            Ok(_) => log::info!("Auto-reconnect successful"),
                            Err(e) => log::error!("Auto-reconnect failed: {}", e),
                        }
                    } else {
                        log::info!("Auto-reconnect disabled, skipping");
                    }
                }
            }
        });
    }

    /// Set connection (for testing purposes only)
    #[cfg(test)]
    pub fn set_connection_for_test(&self, conn: BluetoothConnection) {
        *self.connection.lock().unwrap() = Some(conn);
    }
}

impl Default for BluetoothManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bluetooth_error_display() {
        assert_eq!(
            BluetoothError::NotConnected.to_string(),
            "Bluetooth not connected"
        );
        assert_eq!(
            BluetoothError::DeviceNotFound.to_string(),
            "Bluetooth device not found"
        );
        assert_eq!(
            BluetoothError::SendFailed("timeout".to_string()).to_string(),
            "Failed to send data: timeout"
        );
        assert_eq!(
            BluetoothError::MaxRetriesExceeded.to_string(),
            "Maximum reconnection attempts exceeded"
        );
    }

    #[test]
    fn test_bluetooth_connection_creation() {
        let conn = BluetoothConnection::new("00:11:22:33:44:55".to_string());
        assert_eq!(conn.device_address(), "00:11:22:33:44:55");
        assert!(!conn.is_connected());
    }

    #[tokio::test]
    async fn test_bluetooth_connection_connect_valid_address() {
        let result = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await;
        assert!(result.is_ok());
        
        let conn = result.unwrap();
        assert_eq!(conn.device_address(), "AA:BB:CC:DD:EE:FF");
        assert!(conn.is_connected());
    }

    #[tokio::test]
    async fn test_bluetooth_connection_connect_invalid_address() {
        let result = BluetoothConnection::connect("invalid").await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            BluetoothError::InvalidAddress(addr) => assert_eq!(addr, "invalid"),
            _ => panic!("Expected InvalidAddress error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_connection_connect_short_address() {
        let result = BluetoothConnection::connect("AA:BB:CC").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_bluetooth_connection_connect_wrong_format() {
        let result = BluetoothConnection::connect("AA-BB-CC-DD-EE-FF").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_bluetooth_connection_connect_non_hex() {
        let result = BluetoothConnection::connect("GG:HH:II:JJ:KK:LL").await;
        assert!(result.is_err());
    }

    #[test]
    fn test_bluetooth_connection_disconnect() {
        let mut conn = BluetoothConnection::new("00:11:22:33:44:55".to_string());
        
        // Manually set connected for testing
        conn.connected = true;
        assert!(conn.is_connected());
        
        conn.disconnect();
        assert!(!conn.is_connected());
    }

    #[test]
    fn test_bluetooth_connection_disconnect_when_not_connected() {
        let mut conn = BluetoothConnection::new("00:11:22:33:44:55".to_string());
        assert!(!conn.is_connected());
        
        // Should not panic
        conn.disconnect();
        assert!(!conn.is_connected());
    }

    #[test]
    fn test_spp_uuid_constant() {
        assert_eq!(SPP_UUID, "00001101-0000-1000-8000-00805F9B34FB");
    }

    #[tokio::test]
    async fn test_bluetooth_connection_write_success() {
        let result = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await;
        assert!(result.is_ok());
        
        let mut conn = result.unwrap();
        let data = b"^XA^FO50,50^FDTest^FS^XZ";
        
        let write_result = conn.write(data).await;
        assert!(write_result.is_ok());
    }

    #[tokio::test]
    async fn test_bluetooth_connection_write_not_connected() {
        let mut conn = BluetoothConnection::new("AA:BB:CC:DD:EE:FF".to_string());
        let data = b"test data";
        
        let write_result = conn.write(data).await;
        assert!(write_result.is_err());
        
        match write_result.unwrap_err() {
            BluetoothError::NotConnected => {},
            _ => panic!("Expected NotConnected error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_connection_write_empty_data() {
        let result = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await;
        assert!(result.is_ok());
        
        let mut conn = result.unwrap();
        let data = b"";
        
        let write_result = conn.write(data).await;
        assert!(write_result.is_err());
        
        match write_result.unwrap_err() {
            BluetoothError::SendFailed(_) => {},
            _ => panic!("Expected SendFailed error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_manager_send_command_not_connected() {
        let manager = BluetoothManager::new();
        
        let result = manager.send_command("^XA^FO50,50^FDTest^FS^XZ").await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            BluetoothError::NotConnected => {},
            _ => panic!("Expected NotConnected error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_manager_send_command_success() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        // Manually establish connection for testing
        let conn = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        manager.set_connection_for_test(conn);
        
        let result = manager.send_command("^XA^FO50,50^FDTest^FS^XZ").await;
        assert!(result.is_ok());
        
        // Verify reconnect attempts were reset
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[tokio::test]
    async fn test_bluetooth_manager_send_command_resets_attempts() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        // Set some reconnect attempts
        {
            let mut attempts = manager.reconnect_attempts.lock().unwrap();
            *attempts = 3;
        }
        assert_eq!(manager.reconnect_attempts(), 3);
        
        // Establish connection
        let conn = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        manager.set_connection_for_test(conn);
        
        // Send command should reset attempts
        let result = manager.send_command("test").await;
        assert!(result.is_ok());
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[tokio::test]
    async fn test_bluetooth_manager_send_empty_command() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        // Establish connection
        let conn = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        manager.set_connection_for_test(conn);
        
        // Empty command should fail
        let result = manager.send_command("").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_success() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        // First reconnect attempt should succeed
        let result = manager.reconnect().await;
        assert!(result.is_ok());
        assert!(manager.is_connected());
        assert_eq!(manager.reconnect_attempts(), 0); // Should be reset after success
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_no_device() {
        let config = BluetoothConfig::default(); // No device address
        let manager = BluetoothManager::with_config(config);
        
        let result = manager.reconnect().await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            BluetoothError::DeviceNotFound => {},
            _ => panic!("Expected DeviceNotFound error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_max_attempts() {
        let mut config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        config.max_reconnect_attempts = 2;
        let manager = BluetoothManager::with_config(config);
        
        // Set attempts to max
        {
            let mut attempts = manager.reconnect_attempts.lock().unwrap();
            *attempts = 2;
        }
        
        let result = manager.reconnect().await;
        assert!(result.is_err());
        
        match result.unwrap_err() {
            BluetoothError::MaxRetriesExceeded => {},
            _ => panic!("Expected MaxRetriesExceeded error"),
        }
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_increments_attempts() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        assert_eq!(manager.reconnect_attempts(), 0);
        
        // First reconnect should succeed and reset attempts
        let result = manager.reconnect().await;
        assert!(result.is_ok());
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_exponential_backoff() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        let start = std::time::Instant::now();
        
        // First attempt should wait 2^1 = 2 seconds
        let result = manager.reconnect().await;
        
        let elapsed = start.elapsed();
        
        // Should take at least 2 seconds (with some tolerance)
        assert!(elapsed.as_secs() >= 2);
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_bluetooth_manager_start_connection_monitor() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = Arc::new(BluetoothManager::with_config(config));
        
        // Start the monitor (it runs in background)
        manager.clone().start_connection_monitor();
        
        // Give it a moment to start
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // The monitor should be running in the background
        // We can't easily test its behavior without mocking, but we can verify it doesn't panic
        assert!(!manager.is_connected());
    }

    #[tokio::test]
    async fn test_bluetooth_manager_reconnect_after_disconnect() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        // Establish initial connection
        let conn = BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        manager.set_connection_for_test(conn);
        assert!(manager.is_connected());
        
        // Simulate disconnect
        {
            let mut conn_guard = manager.connection.lock().unwrap();
            if let Some(conn) = conn_guard.as_mut() {
                conn.connected = false;
            }
        }
        assert!(!manager.is_connected());
        
        // Reconnect should work
        let result = manager.reconnect().await;
        assert!(result.is_ok());
        assert!(manager.is_connected());
    }

    #[test]
    fn test_bluetooth_config_auto_reconnect_setting() {
        let mut config = BluetoothConfig::default();
        assert!(config.auto_reconnect);
        
        config.auto_reconnect = false;
        assert!(!config.auto_reconnect);
    }

    #[test]
    fn test_bluetooth_config_max_reconnect_attempts_setting() {
        let mut config = BluetoothConfig::default();
        assert_eq!(config.max_reconnect_attempts, MAX_RECONNECT_ATTEMPTS);
        
        config.max_reconnect_attempts = 10;
        assert_eq!(config.max_reconnect_attempts, 10);
    }

    #[test]
    fn test_bluetooth_config_default() {
        let config = BluetoothConfig::default();
        assert_eq!(config.device_address, "");
        assert!(config.auto_reconnect);
        assert_eq!(config.max_reconnect_attempts, MAX_RECONNECT_ATTEMPTS);
    }

    #[test]
    fn test_bluetooth_config_with_device() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        assert_eq!(config.device_address, "AA:BB:CC:DD:EE:FF");
        assert!(config.auto_reconnect);
        assert_eq!(config.max_reconnect_attempts, MAX_RECONNECT_ATTEMPTS);
    }

    #[test]
    fn test_bluetooth_config_load_defaults() {
        // Clear any environment variables
        std::env::remove_var("BT_DEVICE_ADDRESS");
        std::env::remove_var("BT_AUTO_RECONNECT");
        std::env::remove_var("BT_MAX_RECONNECT_ATTEMPTS");

        let config = BluetoothConfig::load();
        assert_eq!(config.device_address, "");
        assert!(config.auto_reconnect);
        assert_eq!(config.max_reconnect_attempts, MAX_RECONNECT_ATTEMPTS);
    }

    #[test]
    fn test_bluetooth_config_load_from_env() {
        std::env::set_var("BT_DEVICE_ADDRESS", "11:22:33:44:55:66");
        std::env::set_var("BT_AUTO_RECONNECT", "false");
        std::env::set_var("BT_MAX_RECONNECT_ATTEMPTS", "10");

        let config = BluetoothConfig::load();
        assert_eq!(config.device_address, "11:22:33:44:55:66");
        assert!(!config.auto_reconnect);
        assert_eq!(config.max_reconnect_attempts, 10);

        // Cleanup
        std::env::remove_var("BT_DEVICE_ADDRESS");
        std::env::remove_var("BT_AUTO_RECONNECT");
        std::env::remove_var("BT_MAX_RECONNECT_ATTEMPTS");
    }

    #[test]
    fn test_bluetooth_manager_creation() {
        let manager = BluetoothManager::new();
        assert!(!manager.is_connected());
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[test]
    fn test_bluetooth_manager_with_config() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let manager = BluetoothManager::with_config(config);
        
        assert_eq!(manager.device_address(), "AA:BB:CC:DD:EE:FF");
        assert!(!manager.is_connected());
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[test]
    fn test_bluetooth_manager_default() {
        let manager = BluetoothManager::default();
        assert!(!manager.is_connected());
    }

    #[test]
    fn test_bluetooth_manager_reconnect_attempts() {
        let manager = BluetoothManager::new();
        assert_eq!(manager.reconnect_attempts(), 0);

        // Simulate incrementing attempts
        {
            let mut attempts = manager.reconnect_attempts.lock().unwrap();
            *attempts = 3;
        }
        assert_eq!(manager.reconnect_attempts(), 3);

        // Reset attempts
        manager.reset_reconnect_attempts();
        assert_eq!(manager.reconnect_attempts(), 0);
    }

    #[test]
    fn test_bluetooth_manager_empty_device_address() {
        let config = BluetoothConfig::default();
        let manager = BluetoothManager::with_config(config);
        assert_eq!(manager.device_address(), "");
    }

    #[test]
    fn test_bluetooth_error_equality() {
        assert_eq!(BluetoothError::NotConnected, BluetoothError::NotConnected);
        assert_eq!(
            BluetoothError::SendFailed("test".to_string()),
            BluetoothError::SendFailed("test".to_string())
        );
        assert_ne!(BluetoothError::NotConnected, BluetoothError::DeviceNotFound);
    }

    #[test]
    fn test_max_reconnect_attempts_constant() {
        assert_eq!(MAX_RECONNECT_ATTEMPTS, 5);
    }
}
