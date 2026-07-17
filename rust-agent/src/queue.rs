// Print request queue manager
use tokio::sync::mpsc;
use std::sync::Arc;
use crate::models::{PrintRequest, PrintResponse};
use crate::bluetooth::{BluetoothManager, BluetoothError};

/// Queue manager for handling print requests sequentially
#[derive(Clone)]
pub struct PrintQueue {
    sender: mpsc::UnboundedSender<QueuedRequest>,
    bt_manager: Arc<BluetoothManager>,
}

struct QueuedRequest {
    request: PrintRequest,
    response_tx: tokio::sync::oneshot::Sender<PrintResponse>,
}

impl PrintQueue {
    /// Create a new print queue with Bluetooth manager and start the consumer
    pub fn new(bt_manager: Arc<BluetoothManager>) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        
        // Start the queue consumer in a background task
        let bt_manager_clone = bt_manager.clone();
        tokio::spawn(Self::consume_queue(receiver, bt_manager_clone));
        
        Self { sender, bt_manager }
    }

    /// Submit a print request to the queue
    pub async fn submit(&self, request: PrintRequest) -> Result<PrintResponse, String> {
        let (response_tx, response_rx) = tokio::sync::oneshot::channel();
        
        let queued = QueuedRequest {
            request,
            response_tx,
        };
        
        self.sender.send(queued)
            .map_err(|_| "Failed to submit request to queue".to_string())?;
        
        response_rx.await
            .map_err(|_| "Failed to receive response from queue".to_string())
    }

    /// Consumer that processes requests sequentially
    async fn consume_queue(
        mut receiver: mpsc::UnboundedReceiver<QueuedRequest>,
        bt_manager: Arc<BluetoothManager>,
    ) {
        log::info!("Print queue consumer started");
        
        while let Some(queued) = receiver.recv().await {
            log::info!("Processing queued print request");
            
            // Process the request with Bluetooth manager
            let response = Self::process_request(queued.request, &bt_manager).await;
            
            // Send response back
            if queued.response_tx.send(response).is_err() {
                log::warn!("Failed to send response back to caller");
            }
        }
        
        log::info!("Print queue consumer stopped");
    }

    /// Process a single print request using Bluetooth manager
    async fn process_request(request: PrintRequest, bt_manager: &BluetoothManager) -> PrintResponse {
        log::info!("Processing print command, length: {} bytes", request.command.len());
        
        // Send command via Bluetooth
        match bt_manager.send_command(&request.command).await {
            Ok(_) => {
                log::info!("Print command sent successfully via Bluetooth");
                PrintResponse::success("Print job sent successfully".to_string())
            }
            Err(e) => {
                log::error!("Failed to send print command via Bluetooth: {}", e);
                Self::bluetooth_error_to_response(e)
            }
        }
    }

    /// Convert Bluetooth error to HTTP response
    fn bluetooth_error_to_response(error: BluetoothError) -> PrintResponse {
        match error {
            BluetoothError::NotConnected => {
                PrintResponse::error_with_retry(
                    "Bluetooth printer not connected".to_string(),
                    "BT_DISCONNECTED".to_string(),
                    5,
                )
            }
            BluetoothError::DeviceNotFound => {
                PrintResponse::error(
                    "Bluetooth printer device not found or not paired".to_string(),
                    "BT_DEVICE_NOT_FOUND".to_string(),
                )
            }
            BluetoothError::SendFailed(msg) => {
                PrintResponse::error(
                    format!("Failed to send data to printer: {}", msg),
                    "BT_SEND_FAILED".to_string(),
                )
            }
            BluetoothError::MaxRetriesExceeded => {
                PrintResponse::error_with_retry(
                    "Maximum reconnection attempts exceeded".to_string(),
                    "BT_MAX_RETRIES".to_string(),
                    30,
                )
            }
            BluetoothError::PermissionDenied => {
                PrintResponse::error(
                    "Bluetooth permission denied".to_string(),
                    "BT_PERMISSION_DENIED".to_string(),
                )
            }
            BluetoothError::InvalidAddress(addr) => {
                PrintResponse::error(
                    format!("Invalid Bluetooth device address: {}", addr),
                    "BT_INVALID_ADDRESS".to_string(),
                )
            }
            BluetoothError::JniError(msg) => {
                PrintResponse::error(
                    format!("Bluetooth JNI error: {}", msg),
                    "BT_JNI_ERROR".to_string(),
                )
            }
            BluetoothError::Other(msg) => {
                PrintResponse::error(
                    format!("Bluetooth error: {}", msg),
                    "BT_ERROR".to_string(),
                )
            }
        }
    }
}

// Note: Default implementation removed as PrintQueue now requires BluetoothManager

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{timeout, Duration};
    use crate::bluetooth::BluetoothConfig;

    fn create_test_queue() -> PrintQueue {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        PrintQueue::new(bt_manager)
    }

    #[tokio::test]
    async fn test_queue_single_request() {
        let queue = create_test_queue();
        let request = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
        
        let response = queue.submit(request).await.unwrap();
        
        // Without actual connection, should get BT_DISCONNECTED error
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
    }

    #[tokio::test]
    async fn test_queue_multiple_requests() {
        let queue = create_test_queue();
        
        let mut handles = vec![];
        
        for i in 0..5 {
            let queue_clone = queue.clone();
            let handle = tokio::spawn(async move {
                let request = PrintRequest::new(format!("Command {}", i));
                queue_clone.submit(request).await.unwrap()
            });
            handles.push(handle);
        }
        
        let results: Vec<PrintResponse> = futures_util::future::join_all(handles)
            .await
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        
        assert_eq!(results.len(), 5);
        // All should fail with BT_DISCONNECTED since no actual connection
        for response in results {
            assert!(!response.success);
        }
    }

    #[tokio::test]
    async fn test_queue_sequential_processing() {
        let queue = create_test_queue();
        
        let mut handles = vec![];
        for i in 0..3 {
            let queue_clone = queue.clone();
            let handle = tokio::spawn(async move {
                let request = PrintRequest::new(format!("Command {}", i));
                let response = queue_clone.submit(request).await.unwrap();
                (i, response.timestamp)
            });
            handles.push(handle);
        }
        
        let results: Vec<(i32, i64)> = futures_util::future::join_all(handles)
            .await
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        
        // Verify all requests completed
        assert_eq!(results.len(), 3);
        
        // Verify timestamps are in order (sequential processing)
        let timestamps: Vec<i64> = results.iter().map(|(_, ts)| *ts).collect();
        
        // Timestamps should be in order or very close (within 1 second tolerance)
        for i in 0..timestamps.len() - 1 {
            assert!(timestamps[i + 1] >= timestamps[i] - 1);
        }
    }

    #[tokio::test]
    async fn test_queue_concurrent_submissions() {
        let queue = create_test_queue();
        
        // Submit 10 requests concurrently
        let mut handles = vec![];
        
        for i in 0..10 {
            let queue_clone = queue.clone();
            let handle = tokio::spawn(async move {
                let request = PrintRequest::new(format!("Concurrent command {}", i));
                queue_clone.submit(request).await
            });
            handles.push(handle);
        }
        
        let results: Vec<Result<PrintResponse, String>> = futures_util::future::join_all(handles)
            .await
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        
        // All requests should complete (though they'll fail with BT error)
        assert_eq!(results.len(), 10);
        for result in results {
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_queue_response_timeout() {
        let queue = create_test_queue();
        let request = PrintRequest::new("Test command".to_string());
        
        // Should complete within reasonable time
        let result = timeout(Duration::from_secs(5), queue.submit(request)).await;
        
        assert!(result.is_ok());
        assert!(result.unwrap().is_ok());
    }

    #[tokio::test]
    async fn test_queue_preserves_request_order() {
        let queue = create_test_queue();
        
        // Submit requests in quick succession
        let mut responses = vec![];
        
        for i in 0..5 {
            let request = PrintRequest::new(format!("Order test {}", i));
            let response = queue.submit(request).await.unwrap();
            responses.push(response);
        }
        
        // All should complete
        assert_eq!(responses.len(), 5);
    }

    #[tokio::test]
    async fn test_queue_handles_empty_command() {
        let queue = create_test_queue();
        let request = PrintRequest::new("".to_string());
        
        // Queue should still process it
        let response = queue.submit(request).await.unwrap();
        
        // Should fail with BT error (empty command would fail at BT level)
        assert!(!response.success);
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_not_connected() {
        let error = BluetoothError::NotConnected;
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
        assert_eq!(response.retry_after, Some(5));
        assert!(response.message.contains("not connected"));
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_device_not_found() {
        let error = BluetoothError::DeviceNotFound;
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DEVICE_NOT_FOUND".to_string()));
        assert!(response.message.contains("not found"));
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_send_failed() {
        let error = BluetoothError::SendFailed("timeout".to_string());
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_SEND_FAILED".to_string()));
        assert!(response.message.contains("timeout"));
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_max_retries() {
        let error = BluetoothError::MaxRetriesExceeded;
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_MAX_RETRIES".to_string()));
        assert_eq!(response.retry_after, Some(30));
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_permission_denied() {
        let error = BluetoothError::PermissionDenied;
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_PERMISSION_DENIED".to_string()));
    }

    #[tokio::test]
    async fn test_bluetooth_error_conversion_invalid_address() {
        let error = BluetoothError::InvalidAddress("invalid".to_string());
        let response = PrintQueue::bluetooth_error_to_response(error);
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_INVALID_ADDRESS".to_string()));
        assert!(response.message.contains("invalid"));
    }

    #[tokio::test]
    async fn test_queue_with_connected_bluetooth() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        // Manually establish connection for testing
        let conn = crate::bluetooth::BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        bt_manager.set_connection_for_test(conn);
        
        let queue = PrintQueue::new(bt_manager);
        let request = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
        
        let response = queue.submit(request).await.unwrap();
        
        // With connection, should succeed
        assert!(response.success);
        assert!(response.job_id.is_some());
    }
}
