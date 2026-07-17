// Integration tests for the Rust Print Agent
// These tests verify the complete system behavior including
// Bluetooth manager, queue processing, and error handling

use rust_agent::bluetooth::{BluetoothManager, BluetoothConfig, BluetoothError};
use rust_agent::models::{PrintRequest, PrintResponse};
use rust_agent::queue::PrintQueue;
use rust_agent::error::{AgentError, ErrorCode};
use std::sync::Arc;

/// Test: Bluetooth manager initialization and configuration
/// Requirement: 3.1, 3.6
#[tokio::test]
async fn test_bluetooth_manager_initialization() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = BluetoothManager::with_config(config);
    
    assert_eq!(bt_manager.device_address(), "AA:BB:CC:DD:EE:FF");
    assert!(!bt_manager.is_connected());
    assert_eq!(bt_manager.reconnect_attempts(), 0);
}

/// Test: Print queue creation and basic operation
/// Requirement: 6.7
#[tokio::test]
async fn test_print_queue_creation() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);
    
    // Queue should be created successfully
    // Actual submission will fail without BT connection, which is expected
    let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    let result = queue.submit(print_req).await;
    
    assert!(result.is_ok());
    let response = result.unwrap();
    
    // Without BT connection, should get error response
    assert!(!response.success);
    assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
}

/// Test: Sequential processing of multiple requests
/// Requirement: 6.7
#[tokio::test]
async fn test_sequential_request_processing() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let mut responses = vec![];
    
    // Submit multiple requests
    for i in 0..5 {
        let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel{}^FS^XZ", i));
        let response = queue.submit(print_req).await.unwrap();
        responses.push(response);
    }

    // All requests should have been processed
    assert_eq!(responses.len(), 5);
    
    // Verify timestamps are sequential
    for i in 1..responses.len() {
        assert!(responses[i].timestamp >= responses[i-1].timestamp);
    }
    
    // All should have error due to no BT connection
    for response in &responses {
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
    }
}

/// Test: Print request validation
/// Requirement: 6.1, 6.6
#[test]
fn test_print_request_validation() {
    let valid_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    assert!(valid_req.is_valid());
    
    let empty_req = PrintRequest::new("".to_string());
    assert!(!empty_req.is_valid());
    
    let whitespace_req = PrintRequest::new("   ".to_string());
    assert!(!whitespace_req.is_valid());
}

/// Test: Print response creation
/// Requirement: 6.3, 6.4
#[test]
fn test_print_response_creation() {
    // Test success response
    let success = PrintResponse::success("Print completed".to_string());
    assert!(success.success);
    assert!(success.job_id.is_some());
    assert!(success.error_code.is_none());
    assert!(success.retry_after.is_none());
    
    // Test error response
    let error = PrintResponse::error(
        "Connection failed".to_string(),
        "BT_DISCONNECTED".to_string(),
    );
    assert!(!error.success);
    assert!(error.job_id.is_none());
    assert_eq!(error.error_code, Some("BT_DISCONNECTED".to_string()));
    
    // Test error with retry
    let error_retry = PrintResponse::error_with_retry(
        "Service unavailable".to_string(),
        "BT_DISCONNECTED".to_string(),
        5,
    );
    assert!(!error_retry.success);
    assert_eq!(error_retry.retry_after, Some(5));
}

/// Test: Error code mapping
/// Requirement: 6.4, 6.5
#[test]
fn test_error_code_mapping() {
    // Test Bluetooth errors
    assert_eq!(BluetoothError::NotConnected.error_code(), "BT_DISCONNECTED");
    assert_eq!(BluetoothError::NotConnected.retry_after(), Some(5));
    
    assert_eq!(BluetoothError::DeviceNotFound.error_code(), "BT_DEVICE_NOT_FOUND");
    assert_eq!(BluetoothError::DeviceNotFound.retry_after(), Some(10));
    
    assert_eq!(
        BluetoothError::SendFailed("test".to_string()).error_code(),
        "BT_SEND_FAILED"
    );
    assert_eq!(
        BluetoothError::SendFailed("test".to_string()).retry_after(),
        Some(3)
    );
    
    assert_eq!(
        BluetoothError::MaxRetriesExceeded.error_code(),
        "BT_MAX_RETRIES_EXCEEDED"
    );
    assert_eq!(BluetoothError::MaxRetriesExceeded.retry_after(), Some(30));
}

/// Test: Bluetooth manager handles missing device address
/// Requirement: 3.1, 3.6
#[tokio::test]
async fn test_bluetooth_manager_no_device() {
    let config = BluetoothConfig::default();
    let bt_manager = BluetoothManager::with_config(config);
    
    assert_eq!(bt_manager.device_address(), "");
    assert!(!bt_manager.is_connected());
    
    // Attempt to send command should fail
    let result = bt_manager.send_command("^XA^FO50,50^FDTest^FS^XZ").await;
    assert!(result.is_err());
    
    match result {
        Err(BluetoothError::NotConnected) => {
            // Expected error
        }
        _ => panic!("Expected NotConnected error"),
    }
}

/// Test: Concurrent request handling
/// Requirement: 6.7
#[tokio::test]
async fn test_concurrent_requests() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    // Submit multiple concurrent requests
    let mut handles = vec![];
    
    for i in 0..10 {
        let queue_clone = queue.clone();
        let handle = tokio::spawn(async move {
            let print_req = PrintRequest::new(format!("^XA^FO50,50^FDTest{}^FS^XZ", i));
            queue_clone.submit(print_req).await
        });
        handles.push(handle);
    }

    // Wait for all requests to complete
    let mut responses = vec![];
    for handle in handles {
        let result = handle.await.unwrap();
        assert!(result.is_ok());
        responses.push(result.unwrap());
    }

    // All requests should have been processed
    assert_eq!(responses.len(), 10);
    
    // All should have timestamps
    for response in &responses {
        assert!(response.timestamp > 0);
    }
}

/// Test: Response format compliance
/// Requirement: 6.3, 6.4
#[tokio::test]
async fn test_response_format_compliance() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    let response = queue.submit(print_req).await.unwrap();
    
    // Verify all required fields
    assert!(!response.message.is_empty());
    assert!(response.timestamp > 0);
    
    // Verify timestamp is recent (within last minute)
    let now = chrono::Utc::now().timestamp();
    assert!(response.timestamp > now - 60);
    assert!(response.timestamp <= now);
    
    // Verify either job_id or error_code is present
    assert!(response.job_id.is_some() || response.error_code.is_some());
    
    // For error responses, verify error_code format
    if let Some(error_code) = &response.error_code {
        assert!(!error_code.is_empty());
        assert!(error_code.chars().all(|c| c.is_ascii_uppercase() || c == '_'));
    }
}

/// Test: Error handling across different scenarios
/// Requirement: 6.4, 6.5, 6.6
#[tokio::test]
async fn test_error_handling_scenarios() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    // Test 1: Empty command (should be caught by validation)
    let empty_req = PrintRequest::new("".to_string());
    assert!(!empty_req.is_valid());
    
    // Test 2: Valid command but no BT connection
    let valid_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    let response = queue.submit(valid_req).await.unwrap();
    
    assert!(!response.success);
    assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
    assert_eq!(response.retry_after, Some(5));
    
    // Test 3: Whitespace command
    let whitespace_req = PrintRequest::new("   ".to_string());
    assert!(!whitespace_req.is_valid());
}

/// Test: Bluetooth configuration loading
/// Requirement: 3.1, 3.6
#[test]
fn test_bluetooth_configuration() {
    // Test default configuration
    let default_config = BluetoothConfig::default();
    assert_eq!(default_config.device_address, "");
    assert!(default_config.auto_reconnect);
    
    // Test with device address
    let config_with_device = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    assert_eq!(config_with_device.device_address, "AA:BB:CC:DD:EE:FF");
    assert!(config_with_device.auto_reconnect);
}

/// Test: Print request serialization and deserialization
/// Requirement: 6.1
#[test]
fn test_print_request_serialization() {
    let request = PrintRequest::with_printer(
        "^XA^FO50,50^FDTest^FS^XZ".to_string(),
        "00:11:22:33:44:55".to_string(),
    );
    
    // Serialize to JSON
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("command"));
    assert!(json.contains("printer_id"));
    
    // Deserialize back
    let deserialized: PrintRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.command, request.command);
    assert_eq!(deserialized.printer_id, request.printer_id);
}

/// Test: Print response serialization and deserialization
/// Requirement: 6.3, 6.4
#[test]
fn test_print_response_serialization() {
    let response = PrintResponse::error_with_retry(
        "Connection failed".to_string(),
        "BT_DISCONNECTED".to_string(),
        5,
    );
    
    // Serialize to JSON
    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains("success"));
    assert!(json.contains("message"));
    assert!(json.contains("error_code"));
    assert!(json.contains("retry_after"));
    
    // Deserialize back
    let deserialized: PrintResponse = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.success, response.success);
    assert_eq!(deserialized.message, response.message);
    assert_eq!(deserialized.error_code, response.error_code);
    assert_eq!(deserialized.retry_after, response.retry_after);
}
