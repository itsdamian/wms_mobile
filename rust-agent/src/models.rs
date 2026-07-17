// Data models for print requests and responses
use serde::{Deserialize, Serialize};

/// Print request payload from the frontend
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct PrintRequest {
    /// ZPL or TSPL command to send to the printer
    pub command: String,
    /// Optional printer device MAC address
    #[serde(skip_serializing_if = "Option::is_none")]
    pub printer_id: Option<String>,
    /// Optional priority for the print job
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<String>,
}

impl PrintRequest {
    /// Create a new print request with just a command
    pub fn new(command: String) -> Self {
        Self {
            command,
            printer_id: None,
            priority: None,
        }
    }

    /// Create a new print request with command and printer ID
    pub fn with_printer(command: String, printer_id: String) -> Self {
        Self {
            command,
            printer_id: Some(printer_id),
            priority: None,
        }
    }

    /// Validate the print request
    pub fn is_valid(&self) -> bool {
        !self.command.trim().is_empty()
    }
}

/// Print response sent back to the frontend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PrintResponse {
    /// Whether the print job was successful
    pub success: bool,
    /// Human-readable message
    pub message: String,
    /// Unix timestamp when the response was generated
    pub timestamp: i64,
    /// Optional error code for failures
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// Optional job ID for tracking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    /// Optional retry_after in seconds for temporary failures
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u32>,
}

impl PrintResponse {
    /// Create a success response
    pub fn success(message: String) -> Self {
        Self {
            success: true,
            message,
            timestamp: chrono::Utc::now().timestamp(),
            error_code: None,
            job_id: Some(uuid::Uuid::new_v4().to_string()),
            retry_after: None,
        }
    }

    /// Create an error response
    pub fn error(message: String, error_code: String) -> Self {
        Self {
            success: false,
            message,
            timestamp: chrono::Utc::now().timestamp(),
            error_code: Some(error_code),
            job_id: None,
            retry_after: None,
        }
    }

    /// Create an error response with retry_after
    pub fn error_with_retry(message: String, error_code: String, retry_after: u32) -> Self {
        Self {
            success: false,
            message,
            timestamp: chrono::Utc::now().timestamp(),
            error_code: Some(error_code),
            job_id: None,
            retry_after: Some(retry_after),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_request_serialization() {
        let request = PrintRequest {
            command: "^XA^FO50,50^ADN,36,20^FDTest^FS^XZ".to_string(),
            printer_id: Some("00:11:22:33:44:55".to_string()),
            priority: Some("normal".to_string()),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("command"));
        assert!(json.contains("printer_id"));
        assert!(json.contains("priority"));
        assert!(json.contains("^XA^FO50,50"));
    }

    #[test]
    fn test_print_request_deserialization() {
        let json = r#"{
            "command": "^XA^FO50,50^ADN,36,20^FDTest^FS^XZ",
            "printer_id": "00:11:22:33:44:55",
            "priority": "high"
        }"#;

        let request: PrintRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.command, "^XA^FO50,50^ADN,36,20^FDTest^FS^XZ");
        assert_eq!(request.printer_id, Some("00:11:22:33:44:55".to_string()));
        assert_eq!(request.priority, Some("high".to_string()));
    }

    #[test]
    fn test_print_request_deserialization_minimal() {
        let json = r#"{"command": "^XA^FO50,50^FDTest^FS^XZ"}"#;

        let request: PrintRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.command, "^XA^FO50,50^FDTest^FS^XZ");
        assert_eq!(request.printer_id, None);
        assert_eq!(request.priority, None);
    }

    #[test]
    fn test_print_request_serialization_omits_none() {
        let request = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("command"));
        assert!(!json.contains("printer_id"));
        assert!(!json.contains("priority"));
    }

    #[test]
    fn test_print_request_validation() {
        let valid_request = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
        assert!(valid_request.is_valid());

        let empty_request = PrintRequest::new("".to_string());
        assert!(!empty_request.is_valid());

        let whitespace_request = PrintRequest::new("   ".to_string());
        assert!(!whitespace_request.is_valid());
    }

    #[test]
    fn test_print_request_constructors() {
        let request1 = PrintRequest::new("test".to_string());
        assert_eq!(request1.command, "test");
        assert_eq!(request1.printer_id, None);

        let request2 = PrintRequest::with_printer("test".to_string(), "MAC123".to_string());
        assert_eq!(request2.command, "test");
        assert_eq!(request2.printer_id, Some("MAC123".to_string()));
    }

    #[test]
    fn test_print_response_serialization() {
        let response = PrintResponse {
            success: true,
            message: "Print job sent successfully".to_string(),
            timestamp: 1708704000,
            error_code: None,
            job_id: Some("uuid-123".to_string()),
            retry_after: None,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("success"));
        assert!(json.contains("message"));
        assert!(json.contains("timestamp"));
        assert!(json.contains("job_id"));
        assert!(!json.contains("error_code"));
    }

    #[test]
    fn test_print_response_deserialization() {
        let json = r#"{
            "success": false,
            "message": "Bluetooth connection unavailable",
            "timestamp": 1708704000,
            "error_code": "BT_DISCONNECTED",
            "retry_after": 5
        }"#;

        let response: PrintResponse = serde_json::from_str(json).unwrap();
        assert!(!response.success);
        assert_eq!(response.message, "Bluetooth connection unavailable");
        assert_eq!(response.timestamp, 1708704000);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
        assert_eq!(response.retry_after, Some(5));
    }

    #[test]
    fn test_print_response_success_constructor() {
        let response = PrintResponse::success("Print completed".to_string());
        assert!(response.success);
        assert_eq!(response.message, "Print completed");
        assert!(response.job_id.is_some());
        assert!(response.error_code.is_none());
        assert!(response.retry_after.is_none());
    }

    #[test]
    fn test_print_response_error_constructor() {
        let response = PrintResponse::error(
            "Connection failed".to_string(),
            "BT_DISCONNECTED".to_string(),
        );
        assert!(!response.success);
        assert_eq!(response.message, "Connection failed");
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
        assert!(response.job_id.is_none());
        assert!(response.retry_after.is_none());
    }

    #[test]
    fn test_print_response_error_with_retry_constructor() {
        let response = PrintResponse::error_with_retry(
            "Service unavailable".to_string(),
            "BT_DISCONNECTED".to_string(),
            10,
        );
        assert!(!response.success);
        assert_eq!(response.message, "Service unavailable");
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
        assert_eq!(response.retry_after, Some(10));
    }

    #[test]
    fn test_print_response_serialization_omits_none() {
        let response = PrintResponse::success("Done".to_string());
        let json = serde_json::to_string(&response).unwrap();
        
        assert!(json.contains("success"));
        assert!(json.contains("job_id"));
        assert!(!json.contains("error_code"));
        assert!(!json.contains("retry_after"));
    }

    #[test]
    fn test_roundtrip_serialization_request() {
        let original = PrintRequest {
            command: "test command".to_string(),
            printer_id: Some("MAC".to_string()),
            priority: Some("high".to_string()),
        };

        let json = serde_json::to_string(&original).unwrap();
        let deserialized: PrintRequest = serde_json::from_str(&json).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_roundtrip_serialization_response() {
        let original = PrintResponse {
            success: false,
            message: "Error".to_string(),
            timestamp: 1234567890,
            error_code: Some("ERR_CODE".to_string()),
            job_id: None,
            retry_after: Some(5),
        };

        let json = serde_json::to_string(&original).unwrap();
        let deserialized: PrintResponse = serde_json::from_str(&json).unwrap();

        assert_eq!(original, deserialized);
    }
}
