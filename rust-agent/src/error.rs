// Unified error handling module
use actix_web::{HttpResponse, ResponseError};
use std::fmt;
use crate::models::PrintResponse;
use crate::bluetooth::BluetoothError;

/// Unified error types for the print agent
#[derive(Debug, Clone, PartialEq)]
pub enum AgentError {
    /// Network-related errors
    Network(NetworkError),
    /// Bluetooth-related errors
    Bluetooth(BluetoothError),
    /// Internal server errors
    Internal(InternalError),
}

/// Network error types
#[derive(Debug, Clone, PartialEq)]
pub enum NetworkError {
    /// Invalid request format
    InvalidRequest(String),
    /// Missing required field
    MissingField(String),
    /// Malformed JSON
    MalformedJson(String),
    /// Request timeout
    Timeout,
}

/// Internal error types
#[derive(Debug, Clone, PartialEq)]
pub enum InternalError {
    /// Queue processing error
    QueueError(String),
    /// Configuration error
    ConfigError(String),
    /// Unknown internal error
    Unknown(String),
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentError::Network(e) => write!(f, "Network error: {}", e),
            AgentError::Bluetooth(e) => write!(f, "Bluetooth error: {}", e),
            AgentError::Internal(e) => write!(f, "Internal error: {}", e),
        }
    }
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetworkError::InvalidRequest(msg) => write!(f, "Invalid request: {}", msg),
            NetworkError::MissingField(field) => write!(f, "Missing required field: {}", field),
            NetworkError::MalformedJson(msg) => write!(f, "Malformed JSON: {}", msg),
            NetworkError::Timeout => write!(f, "Request timeout"),
        }
    }
}

impl fmt::Display for InternalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InternalError::QueueError(msg) => write!(f, "Queue error: {}", msg),
            InternalError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            InternalError::Unknown(msg) => write!(f, "Unknown error: {}", msg),
        }
    }
}

impl std::error::Error for AgentError {}
impl std::error::Error for NetworkError {}
impl std::error::Error for InternalError {}

/// Convert BluetoothError to AgentError
impl From<BluetoothError> for AgentError {
    fn from(error: BluetoothError) -> Self {
        AgentError::Bluetooth(error)
    }
}

/// Convert NetworkError to AgentError
impl From<NetworkError> for AgentError {
    fn from(error: NetworkError) -> Self {
        AgentError::Network(error)
    }
}

/// Convert InternalError to AgentError
impl From<InternalError> for AgentError {
    fn from(error: InternalError) -> Self {
        AgentError::Internal(error)
    }
}

/// Error code mapping for API responses
pub trait ErrorCode {
    fn error_code(&self) -> String;
    fn retry_after(&self) -> Option<u32>;
}

impl ErrorCode for BluetoothError {
    fn error_code(&self) -> String {
        match self {
            BluetoothError::NotConnected => "BT_DISCONNECTED".to_string(),
            BluetoothError::DeviceNotFound => "BT_DEVICE_NOT_FOUND".to_string(),
            BluetoothError::SendFailed(_) => "BT_SEND_FAILED".to_string(),
            BluetoothError::MaxRetriesExceeded => "BT_MAX_RETRIES_EXCEEDED".to_string(),
            BluetoothError::PermissionDenied => "BT_PERMISSION_DENIED".to_string(),
            BluetoothError::InvalidAddress(_) => "BT_INVALID_ADDRESS".to_string(),
            BluetoothError::JniError(_) => "BT_JNI_ERROR".to_string(),
            BluetoothError::Other(_) => "BT_ERROR".to_string(),
        }
    }

    fn retry_after(&self) -> Option<u32> {
        match self {
            BluetoothError::NotConnected => Some(5),
            BluetoothError::DeviceNotFound => Some(10),
            BluetoothError::SendFailed(_) => Some(3),
            BluetoothError::MaxRetriesExceeded => Some(30),
            _ => None,
        }
    }
}

impl ErrorCode for NetworkError {
    fn error_code(&self) -> String {
        match self {
            NetworkError::InvalidRequest(_) => "INVALID_REQUEST".to_string(),
            NetworkError::MissingField(_) => "MISSING_FIELD".to_string(),
            NetworkError::MalformedJson(_) => "MALFORMED_JSON".to_string(),
            NetworkError::Timeout => "REQUEST_TIMEOUT".to_string(),
        }
    }

    fn retry_after(&self) -> Option<u32> {
        match self {
            NetworkError::Timeout => Some(5),
            _ => None,
        }
    }
}

impl ErrorCode for InternalError {
    fn error_code(&self) -> String {
        match self {
            InternalError::QueueError(_) => "QUEUE_ERROR".to_string(),
            InternalError::ConfigError(_) => "CONFIG_ERROR".to_string(),
            InternalError::Unknown(_) => "INTERNAL_ERROR".to_string(),
        }
    }

    fn retry_after(&self) -> Option<u32> {
        match self {
            InternalError::QueueError(_) => Some(5),
            _ => None,
        }
    }
}

impl ErrorCode for AgentError {
    fn error_code(&self) -> String {
        match self {
            AgentError::Network(e) => e.error_code(),
            AgentError::Bluetooth(e) => e.error_code(),
            AgentError::Internal(e) => e.error_code(),
        }
    }

    fn retry_after(&self) -> Option<u32> {
        match self {
            AgentError::Network(e) => e.retry_after(),
            AgentError::Bluetooth(e) => e.retry_after(),
            AgentError::Internal(e) => e.retry_after(),
        }
    }
}

/// Convert AgentError to HTTP response
impl ResponseError for AgentError {
    fn error_response(&self) -> HttpResponse {
        let error_code = self.error_code();
        let retry_after = self.retry_after();
        
        let response = if let Some(retry) = retry_after {
            PrintResponse::error_with_retry(
                self.to_string(),
                error_code,
                retry,
            )
        } else {
            PrintResponse::error(
                self.to_string(),
                error_code,
            )
        };

        match self {
            AgentError::Network(NetworkError::InvalidRequest(_)) |
            AgentError::Network(NetworkError::MissingField(_)) |
            AgentError::Network(NetworkError::MalformedJson(_)) => {
                HttpResponse::BadRequest().json(response)
            }
            AgentError::Network(NetworkError::Timeout) => {
                HttpResponse::RequestTimeout().json(response)
            }
            AgentError::Bluetooth(_) => {
                HttpResponse::ServiceUnavailable().json(response)
            }
            AgentError::Internal(_) => {
                HttpResponse::InternalServerError().json(response)
            }
        }
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            AgentError::Network(NetworkError::InvalidRequest(_)) |
            AgentError::Network(NetworkError::MissingField(_)) |
            AgentError::Network(NetworkError::MalformedJson(_)) => {
                actix_web::http::StatusCode::BAD_REQUEST
            }
            AgentError::Network(NetworkError::Timeout) => {
                actix_web::http::StatusCode::REQUEST_TIMEOUT
            }
            AgentError::Bluetooth(_) => {
                actix_web::http::StatusCode::SERVICE_UNAVAILABLE
            }
            AgentError::Internal(_) => {
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bluetooth_error_codes() {
        assert_eq!(
            BluetoothError::NotConnected.error_code(),
            "BT_DISCONNECTED"
        );
        assert_eq!(
            BluetoothError::DeviceNotFound.error_code(),
            "BT_DEVICE_NOT_FOUND"
        );
        assert_eq!(
            BluetoothError::SendFailed("test".to_string()).error_code(),
            "BT_SEND_FAILED"
        );
        assert_eq!(
            BluetoothError::MaxRetriesExceeded.error_code(),
            "BT_MAX_RETRIES_EXCEEDED"
        );
        assert_eq!(
            BluetoothError::PermissionDenied.error_code(),
            "BT_PERMISSION_DENIED"
        );
        assert_eq!(
            BluetoothError::InvalidAddress("test".to_string()).error_code(),
            "BT_INVALID_ADDRESS"
        );
        assert_eq!(
            BluetoothError::JniError("test".to_string()).error_code(),
            "BT_JNI_ERROR"
        );
        assert_eq!(
            BluetoothError::Other("test".to_string()).error_code(),
            "BT_ERROR"
        );
    }

    #[test]
    fn test_bluetooth_error_retry_after() {
        assert_eq!(BluetoothError::NotConnected.retry_after(), Some(5));
        assert_eq!(BluetoothError::DeviceNotFound.retry_after(), Some(10));
        assert_eq!(
            BluetoothError::SendFailed("test".to_string()).retry_after(),
            Some(3)
        );
        assert_eq!(
            BluetoothError::MaxRetriesExceeded.retry_after(),
            Some(30)
        );
        assert_eq!(BluetoothError::PermissionDenied.retry_after(), None);
        assert_eq!(
            BluetoothError::InvalidAddress("test".to_string()).retry_after(),
            None
        );
    }

    #[test]
    fn test_network_error_codes() {
        assert_eq!(
            NetworkError::InvalidRequest("test".to_string()).error_code(),
            "INVALID_REQUEST"
        );
        assert_eq!(
            NetworkError::MissingField("command".to_string()).error_code(),
            "MISSING_FIELD"
        );
        assert_eq!(
            NetworkError::MalformedJson("test".to_string()).error_code(),
            "MALFORMED_JSON"
        );
        assert_eq!(NetworkError::Timeout.error_code(), "REQUEST_TIMEOUT");
    }

    #[test]
    fn test_network_error_retry_after() {
        assert_eq!(
            NetworkError::InvalidRequest("test".to_string()).retry_after(),
            None
        );
        assert_eq!(
            NetworkError::MissingField("test".to_string()).retry_after(),
            None
        );
        assert_eq!(NetworkError::Timeout.retry_after(), Some(5));
    }

    #[test]
    fn test_internal_error_codes() {
        assert_eq!(
            InternalError::QueueError("test".to_string()).error_code(),
            "QUEUE_ERROR"
        );
        assert_eq!(
            InternalError::ConfigError("test".to_string()).error_code(),
            "CONFIG_ERROR"
        );
        assert_eq!(
            InternalError::Unknown("test".to_string()).error_code(),
            "INTERNAL_ERROR"
        );
    }

    #[test]
    fn test_internal_error_retry_after() {
        assert_eq!(
            InternalError::QueueError("test".to_string()).retry_after(),
            Some(5)
        );
        assert_eq!(
            InternalError::ConfigError("test".to_string()).retry_after(),
            None
        );
        assert_eq!(
            InternalError::Unknown("test".to_string()).retry_after(),
            None
        );
    }

    #[test]
    fn test_agent_error_from_bluetooth() {
        let bt_error = BluetoothError::NotConnected;
        let agent_error: AgentError = bt_error.clone().into();
        
        match agent_error {
            AgentError::Bluetooth(e) => assert_eq!(e, bt_error),
            _ => panic!("Expected Bluetooth error"),
        }
    }

    #[test]
    fn test_agent_error_from_network() {
        let net_error = NetworkError::InvalidRequest("test".to_string());
        let agent_error: AgentError = net_error.clone().into();
        
        match agent_error {
            AgentError::Network(e) => assert_eq!(e, net_error),
            _ => panic!("Expected Network error"),
        }
    }

    #[test]
    fn test_agent_error_from_internal() {
        let int_error = InternalError::QueueError("test".to_string());
        let agent_error: AgentError = int_error.clone().into();
        
        match agent_error {
            AgentError::Internal(e) => assert_eq!(e, int_error),
            _ => panic!("Expected Internal error"),
        }
    }

    #[test]
    fn test_agent_error_code_delegation() {
        let bt_error = AgentError::Bluetooth(BluetoothError::NotConnected);
        assert_eq!(bt_error.error_code(), "BT_DISCONNECTED");
        assert_eq!(bt_error.retry_after(), Some(5));

        let net_error = AgentError::Network(NetworkError::InvalidRequest("test".to_string()));
        assert_eq!(net_error.error_code(), "INVALID_REQUEST");
        assert_eq!(net_error.retry_after(), None);

        let int_error = AgentError::Internal(InternalError::QueueError("test".to_string()));
        assert_eq!(int_error.error_code(), "QUEUE_ERROR");
        assert_eq!(int_error.retry_after(), Some(5));
    }

    #[test]
    fn test_agent_error_display() {
        let bt_error = AgentError::Bluetooth(BluetoothError::NotConnected);
        assert_eq!(bt_error.to_string(), "Bluetooth error: Bluetooth not connected");

        let net_error = AgentError::Network(NetworkError::InvalidRequest("empty command".to_string()));
        assert_eq!(net_error.to_string(), "Network error: Invalid request: empty command");

        let int_error = AgentError::Internal(InternalError::QueueError("full".to_string()));
        assert_eq!(int_error.to_string(), "Internal error: Queue error: full");
    }

    #[test]
    fn test_network_error_display() {
        assert_eq!(
            NetworkError::InvalidRequest("test".to_string()).to_string(),
            "Invalid request: test"
        );
        assert_eq!(
            NetworkError::MissingField("command".to_string()).to_string(),
            "Missing required field: command"
        );
        assert_eq!(
            NetworkError::MalformedJson("syntax error".to_string()).to_string(),
            "Malformed JSON: syntax error"
        );
        assert_eq!(NetworkError::Timeout.to_string(), "Request timeout");
    }

    #[test]
    fn test_internal_error_display() {
        assert_eq!(
            InternalError::QueueError("full".to_string()).to_string(),
            "Queue error: full"
        );
        assert_eq!(
            InternalError::ConfigError("missing file".to_string()).to_string(),
            "Configuration error: missing file"
        );
        assert_eq!(
            InternalError::Unknown("panic".to_string()).to_string(),
            "Unknown error: panic"
        );
    }

    #[test]
    fn test_agent_error_status_code() {
        let bt_error = AgentError::Bluetooth(BluetoothError::NotConnected);
        assert_eq!(bt_error.status_code(), actix_web::http::StatusCode::SERVICE_UNAVAILABLE);

        let net_error = AgentError::Network(NetworkError::InvalidRequest("test".to_string()));
        assert_eq!(net_error.status_code(), actix_web::http::StatusCode::BAD_REQUEST);

        let timeout_error = AgentError::Network(NetworkError::Timeout);
        assert_eq!(timeout_error.status_code(), actix_web::http::StatusCode::REQUEST_TIMEOUT);

        let int_error = AgentError::Internal(InternalError::QueueError("test".to_string()));
        assert_eq!(int_error.status_code(), actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_error_response_format() {
        use actix_web::body::MessageBody;
        
        let bt_error = AgentError::Bluetooth(BluetoothError::NotConnected);
        let response = bt_error.error_response();
        
        assert_eq!(response.status(), actix_web::http::StatusCode::SERVICE_UNAVAILABLE);
        
        // Verify content type is JSON
        let content_type = response.headers().get("content-type");
        assert!(content_type.is_some());
    }

    #[test]
    fn test_error_response_with_retry() {
        let bt_error = AgentError::Bluetooth(BluetoothError::NotConnected);
        let response = bt_error.error_response();
        
        assert_eq!(response.status(), actix_web::http::StatusCode::SERVICE_UNAVAILABLE);
    }

    #[test]
    fn test_error_response_without_retry() {
        let net_error = AgentError::Network(NetworkError::InvalidRequest("test".to_string()));
        let response = net_error.error_response();
        
        assert_eq!(response.status(), actix_web::http::StatusCode::BAD_REQUEST);
    }

    #[test]
    fn test_all_bluetooth_error_conversions() {
        let errors = vec![
            BluetoothError::NotConnected,
            BluetoothError::DeviceNotFound,
            BluetoothError::SendFailed("test".to_string()),
            BluetoothError::MaxRetriesExceeded,
            BluetoothError::PermissionDenied,
            BluetoothError::InvalidAddress("test".to_string()),
            BluetoothError::JniError("test".to_string()),
            BluetoothError::Other("test".to_string()),
        ];

        for error in errors {
            let agent_error: AgentError = error.clone().into();
            assert!(matches!(agent_error, AgentError::Bluetooth(_)));
            
            // Verify error code is not empty
            assert!(!agent_error.error_code().is_empty());
        }
    }

    #[test]
    fn test_all_network_error_conversions() {
        let errors = vec![
            NetworkError::InvalidRequest("test".to_string()),
            NetworkError::MissingField("field".to_string()),
            NetworkError::MalformedJson("json".to_string()),
            NetworkError::Timeout,
        ];

        for error in errors {
            let agent_error: AgentError = error.clone().into();
            assert!(matches!(agent_error, AgentError::Network(_)));
            
            // Verify error code is not empty
            assert!(!agent_error.error_code().is_empty());
        }
    }

    #[test]
    fn test_all_internal_error_conversions() {
        let errors = vec![
            InternalError::QueueError("test".to_string()),
            InternalError::ConfigError("test".to_string()),
            InternalError::Unknown("test".to_string()),
        ];

        for error in errors {
            let agent_error: AgentError = error.clone().into();
            assert!(matches!(agent_error, AgentError::Internal(_)));
            
            // Verify error code is not empty
            assert!(!agent_error.error_code().is_empty());
        }
    }
}
