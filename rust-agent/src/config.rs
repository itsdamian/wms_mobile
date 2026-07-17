// Configuration management module
// Requirements: 3.1, 7.1

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime};
use log::{info, warn, error};

/// Application configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// WMS frontend URL
    #[serde(default = "default_wms_url")]
    pub wms_frontend_url: String,
    
    /// Rust agent HTTP server port
    #[serde(default = "default_port")]
    pub rust_agent_port: u16,
    
    /// Bluetooth device MAC address
    pub bluetooth_device_mac: Option<String>,
    
    /// Enable automatic reconnection
    #[serde(default = "default_auto_reconnect")]
    pub auto_reconnect: bool,
    
    /// Maximum reconnection attempts
    #[serde(default = "default_max_reconnect_attempts")]
    pub max_reconnect_attempts: u32,
    
    /// Log level (trace, debug, info, warn, error)
    #[serde(default = "default_log_level")]
    pub log_level: String,
    
    /// Request timeout in seconds
    #[serde(default = "default_request_timeout")]
    pub request_timeout_secs: u64,
}

// Default value functions
fn default_wms_url() -> String {
    "https://wms.example.com".to_string()
}

fn default_port() -> u16 {
    3100
}

fn default_auto_reconnect() -> bool {
    true
}

fn default_max_reconnect_attempts() -> u32 {
    5
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_request_timeout() -> u64 {
    3
}

impl Default for Config {
    fn default() -> Self {
        Config {
            wms_frontend_url: default_wms_url(),
            rust_agent_port: default_port(),
            bluetooth_device_mac: None,
            auto_reconnect: default_auto_reconnect(),
            max_reconnect_attempts: default_max_reconnect_attempts(),
            log_level: default_log_level(),
            request_timeout_secs: default_request_timeout(),
        }
    }
}

/// Configuration manager with hot-reload support
pub struct ConfigManager {
    config: Arc<RwLock<Config>>,
    config_path: PathBuf,
    last_modified: Arc<RwLock<Option<SystemTime>>>,
}

impl ConfigManager {
    /// Creates a new ConfigManager with the specified config file path
    pub fn new<P: AsRef<Path>>(config_path: P) -> Self {
        let config_path = config_path.as_ref().to_path_buf();
        
        // Load initial configuration
        let config = Self::load_config_from_file(&config_path)
            .unwrap_or_else(|e| {
                warn!("Failed to load config from {:?}: {}. Using defaults.", config_path, e);
                Config::default()
            });
        
        let last_modified = Self::get_file_modified_time(&config_path);
        
        ConfigManager {
            config: Arc::new(RwLock::new(config)),
            config_path,
            last_modified: Arc::new(RwLock::new(last_modified)),
        }
    }
    
    /// Loads configuration from file
    fn load_config_from_file<P: AsRef<Path>>(path: P) -> Result<Config, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    /// Gets the last modified time of the config file
    fn get_file_modified_time<P: AsRef<Path>>(path: P) -> Option<SystemTime> {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    }
    
    /// Gets a clone of the current configuration
    pub fn get_config(&self) -> Config {
        self.config.read().unwrap().clone()
    }
    
    /// Reloads configuration from file if it has been modified
    pub fn reload_if_changed(&self) -> bool {
        let current_modified = Self::get_file_modified_time(&self.config_path);
        let last_modified = *self.last_modified.read().unwrap();
        
        // Check if file has been modified
        if current_modified != last_modified {
            info!("Config file modified, reloading...");
            
            match Self::load_config_from_file(&self.config_path) {
                Ok(new_config) => {
                    *self.config.write().unwrap() = new_config;
                    *self.last_modified.write().unwrap() = current_modified;
                    info!("Configuration reloaded successfully");
                    true
                }
                Err(e) => {
                    error!("Failed to reload config: {}. Keeping current config.", e);
                    false
                }
            }
        } else {
            false
        }
    }
    
    /// Saves the current configuration to file
    pub fn save_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config = self.config.read().unwrap();
        let json = serde_json::to_string_pretty(&*config)?;
        fs::write(&self.config_path, json)?;
        
        // Update last modified time
        *self.last_modified.write().unwrap() = Self::get_file_modified_time(&self.config_path);
        
        info!("Configuration saved to {:?}", self.config_path);
        Ok(())
    }
    
    /// Updates the Bluetooth device MAC address
    pub fn update_bluetooth_mac(&self, mac: String) {
        let mut config = self.config.write().unwrap();
        config.bluetooth_device_mac = Some(mac);
        info!("Bluetooth MAC address updated");
    }
    
    /// Starts a background thread to monitor config file changes
    pub fn start_hot_reload_monitor(&self, check_interval: Duration) -> std::thread::JoinHandle<()> {
        let config_manager = ConfigManager {
            config: Arc::clone(&self.config),
            config_path: self.config_path.clone(),
            last_modified: Arc::clone(&self.last_modified),
        };
        
        std::thread::spawn(move || {
            info!("Config hot-reload monitor started (interval: {:?})", check_interval);
            
            loop {
                std::thread::sleep(check_interval);
                config_manager.reload_if_changed();
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.wms_frontend_url, "https://wms.example.com");
        assert_eq!(config.rust_agent_port, 3100);
        assert_eq!(config.auto_reconnect, true);
        assert_eq!(config.max_reconnect_attempts, 5);
        assert_eq!(config.log_level, "info");
    }
    
    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();
        
        assert_eq!(config.wms_frontend_url, deserialized.wms_frontend_url);
        assert_eq!(config.rust_agent_port, deserialized.rust_agent_port);
    }
    
    #[test]
    fn test_load_config_from_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let config_json = r#"{
            "wms_frontend_url": "https://test.example.com",
            "rust_agent_port": 4000,
            "bluetooth_device_mac": "00:11:22:33:44:55",
            "auto_reconnect": false,
            "max_reconnect_attempts": 3,
            "log_level": "debug",
            "request_timeout_secs": 5
        }"#;
        
        temp_file.write_all(config_json.as_bytes()).unwrap();
        temp_file.flush().unwrap();
        
        let config = ConfigManager::load_config_from_file(temp_file.path()).unwrap();
        
        assert_eq!(config.wms_frontend_url, "https://test.example.com");
        assert_eq!(config.rust_agent_port, 4000);
        assert_eq!(config.bluetooth_device_mac, Some("00:11:22:33:44:55".to_string()));
        assert_eq!(config.auto_reconnect, false);
        assert_eq!(config.max_reconnect_attempts, 3);
        assert_eq!(config.log_level, "debug");
        assert_eq!(config.request_timeout_secs, 5);
    }
    
    #[test]
    fn test_config_manager_get_config() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let config_json = r#"{"wms_frontend_url": "https://test.com"}"#;
        temp_file.write_all(config_json.as_bytes()).unwrap();
        temp_file.flush().unwrap();
        
        let manager = ConfigManager::new(temp_file.path());
        let config = manager.get_config();
        
        assert_eq!(config.wms_frontend_url, "https://test.com");
    }
    
    #[test]
    fn test_update_bluetooth_mac() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path());
        
        manager.update_bluetooth_mac("AA:BB:CC:DD:EE:FF".to_string());
        let config = manager.get_config();
        
        assert_eq!(config.bluetooth_device_mac, Some("AA:BB:CC:DD:EE:FF".to_string()));
    }
    
    #[test]
    fn test_save_config() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path());
        
        manager.update_bluetooth_mac("11:22:33:44:55:66".to_string());
        manager.save_config().unwrap();
        
        // Reload and verify
        let content = fs::read_to_string(temp_file.path()).unwrap();
        let config: Config = serde_json::from_str(&content).unwrap();
        
        assert_eq!(config.bluetooth_device_mac, Some("11:22:33:44:55:66".to_string()));
    }
}
