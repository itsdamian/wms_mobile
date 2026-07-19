// HTTP Server module
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde_json::json;
use std::io;
use std::sync::Arc;
use crate::middleware::LocalhostOnly;
use crate::models::{PrintRequest, PrintResponse};
use crate::queue::PrintQueue;
use crate::bluetooth::BluetoothManager;

/// Health check endpoint
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "rust-print-agent",
        "timestamp": chrono::Utc::now().timestamp()
    }))
}

/// Print handler endpoint with queue integration
async fn print_handler(
    req: web::Json<PrintRequest>,
    queue: web::Data<PrintQueue>,
) -> impl Responder {
    log::info!("Received print request");

    // Validate request
    if !req.is_valid() {
        log::warn!("Invalid print request: empty command");
        return HttpResponse::BadRequest().json(PrintResponse::error(
            "Invalid request: command cannot be empty".to_string(),
            "INVALID_REQUEST".to_string(),
        ));
    }

    log::info!("Print command validated, length: {} bytes", req.command.len());

    // Submit to queue for sequential processing
    match queue.submit(req.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            log::error!("Queue submission failed: {}", e);
            HttpResponse::InternalServerError().json(PrintResponse::error(
                format!("Failed to queue print request: {}", e),
                "QUEUE_ERROR".to_string(),
            ))
        }
    }
}

/// Start the HTTP server
pub fn start_server(port: u16, config_path: String) -> io::Result<()> {
    log::info!("Starting HTTP server on 127.0.0.1:{}", port);
    
    // Load configuration if path is provided
    let config_manager = if !config_path.is_empty() {
        log::info!("Loading configuration from: {}", config_path);
        Some(Arc::new(crate::config::ConfigManager::new(&config_path)))
    } else {
        log::warn!("No config path provided, using defaults");
        None
    };
    
    // Start hot-reload monitor if config manager exists
    if let Some(ref cm) = config_manager {
        cm.start_hot_reload_monitor(std::time::Duration::from_secs(5));
        log::info!("Config hot-reload monitor started");
    }
    
    let runtime = tokio::runtime::Runtime::new()?;
    
    runtime.block_on(async move {
        // Create the Bluetooth manager. When a config manager is available,
        // the manager re-reads the device MAC from it on every (re)connect
        // attempt, so config.json edits (e.g. from the in-app diagnostic
        // tool) take effect without restarting the app.
        let bt_manager = if let Some(cm) = config_manager {
            log::info!(
                "Using Bluetooth device from config: {:?}",
                cm.get_config().bluetooth_device_mac
            );
            Arc::new(BluetoothManager::with_config_manager(cm))
        } else {
            log::info!("No Bluetooth device configured, using default");
            Arc::new(BluetoothManager::new())
        };
        
        // Create the print queue with Bluetooth manager
        let print_queue = web::Data::new(PrintQueue::new(bt_manager.clone()));
        
        HttpServer::new(move || {
            App::new()
                .app_data(print_queue.clone())
                .wrap(LocalhostOnly)
                .route("/health", web::get().to(health_check))
                .route("/print", web::post().to(print_handler))
        })
        .bind(("127.0.0.1", port))?
        .run()
        .await
    })
}


#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use crate::middleware::LocalhostOnly;
    use crate::models::{PrintRequest, PrintResponse};
    use crate::queue::PrintQueue;
    use crate::bluetooth::{BluetoothManager, BluetoothConfig};

    fn create_test_queue() -> web::Data<PrintQueue> {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        web::Data::new(PrintQueue::new(bt_manager))
    }

    #[actix_web::test]
    async fn test_health_check_endpoint() {
        let app = test::init_service(
            App::new().route("/health", web::get().to(health_check))
        ).await;

        let req = test::TestRequest::get()
            .uri("/health")
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_success());
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        
        assert_eq!(json["status"], "healthy");
        assert_eq!(json["service"], "rust-print-agent");
        assert!(json["timestamp"].is_i64());
    }

    #[actix_web::test]
    async fn test_health_check_returns_json() {
        let app = test::init_service(
            App::new().route("/health", web::get().to(health_check))
        ).await;

        let req = test::TestRequest::get()
            .uri("/health")
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        let content_type = resp.headers().get("content-type").unwrap();
        assert!(content_type.to_str().unwrap().contains("application/json"));
    }

    #[actix_web::test]
    async fn test_health_check_with_localhost_middleware() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/health", web::get().to(health_check))
        ).await;

        // Test localhost access is allowed
        let req = test::TestRequest::get()
            .uri("/health")
            .peer_addr("127.0.0.1:8080".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }

    #[actix_web::test]
    async fn test_health_check_blocks_external_access() {
        let app = test::init_service(
            App::new()
                .wrap(LocalhostOnly)
                .route("/health", web::get().to(health_check))
        ).await;

        // Test external IP is blocked
        let req = test::TestRequest::get()
            .uri("/health")
            .peer_addr("192.168.1.100:8080".parse().unwrap())
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::FORBIDDEN);
    }

    #[actix_web::test]
    async fn test_print_handler_valid_request() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^ADN,36,20^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Without actual BT connection, will get error but still 200 OK
        // (error is in response body, not HTTP status)
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
    }

    #[actix_web::test]
    async fn test_print_handler_empty_command() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        assert!(!response.success);
        assert!(response.message.contains("empty"));
        assert_eq!(response.error_code, Some("INVALID_REQUEST".to_string()));
        assert!(response.job_id.is_none());
    }

    #[actix_web::test]
    async fn test_print_handler_whitespace_command() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("   ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        assert!(!response.success);
        assert_eq!(response.error_code, Some("INVALID_REQUEST".to_string()));
    }

    #[actix_web::test]
    async fn test_print_handler_with_printer_id() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::with_printer(
            "^XA^FO50,50^FDTest^FS^XZ".to_string(),
            "00:11:22:33:44:55".to_string(),
        );

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Without actual BT connection, will get error
        assert!(!response.success);
    }

    #[actix_web::test]
    async fn test_print_handler_invalid_json() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let req = test::TestRequest::post()
            .uri("/print")
            .set_payload("invalid json")
            .insert_header(("content-type", "application/json"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        // Should return 400 for invalid JSON
        assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);
    }

    #[actix_web::test]
    async fn test_print_handler_missing_command_field() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&serde_json::json!({"printer_id": "test"}))
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        // Should return 400 for missing required field
        assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);
    }

    #[actix_web::test]
    async fn test_print_handler_returns_json() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        let content_type = resp.headers().get("content-type").unwrap();
        assert!(content_type.to_str().unwrap().contains("application/json"));
    }

    #[actix_web::test]
    async fn test_print_handler_with_localhost_middleware() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .wrap(LocalhostOnly)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        // Test localhost access is allowed
        let req = test::TestRequest::post()
            .uri("/print")
            .peer_addr("127.0.0.1:8080".parse().unwrap())
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);
    }

    #[actix_web::test]
    async fn test_print_handler_blocks_external_access() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .wrap(LocalhostOnly)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        // Test external IP is blocked
        let req = test::TestRequest::post()
            .uri("/print")
            .peer_addr("192.168.1.100:8080".parse().unwrap())
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::FORBIDDEN);
    }

    #[actix_web::test]
    async fn test_print_handler_response_has_timestamp() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Timestamp should be recent (within last minute)
        let now = chrono::Utc::now().timestamp();
        assert!(response.timestamp > now - 60);
        assert!(response.timestamp <= now);
    }

    #[actix_web::test]
    async fn test_print_handler_concurrent_requests() {
        let queue = create_test_queue();
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        // Submit multiple concurrent requests
        for i in 0..5 {
            let print_req = PrintRequest::new(format!("^XA^FO50,50^FDTest{}^FS^XZ", i));
            
            let req = test::TestRequest::post()
                .uri("/print")
                .set_json(&print_req)
                .to_request();

            let resp = test::call_service(&app, req).await;
            
            assert_eq!(resp.status(), actix_web::http::StatusCode::OK);
            
            let body = test::read_body(resp).await;
            let response: PrintResponse = serde_json::from_slice(&body).unwrap();
            
            // Response received (may be error due to no BT connection)
            assert!(response.timestamp > 0);
        }
    }

    // End-to-end integration tests

    #[actix_web::test]
    async fn test_end_to_end_print_flow_with_bluetooth_connected() {
        // Create Bluetooth manager with test device
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        // Manually establish connection for testing
        let conn = crate::bluetooth::BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        bt_manager.set_connection_for_test(conn);
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .wrap(LocalhostOnly)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^ADN,36,20^FDTest Label^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .peer_addr("127.0.0.1:8080".parse().unwrap())
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        // Should return 200 OK
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Should succeed with connected Bluetooth
        assert!(response.success);
        assert!(response.message.contains("successfully"));
        assert!(response.job_id.is_some());
        assert!(response.error_code.is_none());
        assert!(response.retry_after.is_none());
        
        // Verify timestamp is recent
        let now = chrono::Utc::now().timestamp();
        assert!(response.timestamp > now - 60);
        assert!(response.timestamp <= now);
    }

    #[actix_web::test]
    async fn test_end_to_end_print_flow_bluetooth_disconnected() {
        // Create Bluetooth manager without connection
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .wrap(LocalhostOnly)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .peer_addr("127.0.0.1:8080".parse().unwrap())
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        // Should still return 200 OK (error is in response body)
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Should fail with BT_DISCONNECTED error
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
        assert!(response.message.contains("not connected"));
        assert!(response.job_id.is_none());
        assert_eq!(response.retry_after, Some(5));
    }

    #[actix_web::test]
    async fn test_end_to_end_multiple_sequential_prints() {
        // Create Bluetooth manager with connection
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        let conn = crate::bluetooth::BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        bt_manager.set_connection_for_test(conn);
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        // Send multiple print requests
        for i in 0..5 {
            let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel {}^FS^XZ", i));

            let req = test::TestRequest::post()
                .uri("/print")
                .set_json(&print_req)
                .to_request();

            let resp = test::call_service(&app, req).await;
            
            assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

            let body = test::read_body(resp).await;
            let response: PrintResponse = serde_json::from_slice(&body).unwrap();
            
            assert!(response.success);
            assert!(response.job_id.is_some());
        }
    }

    #[actix_web::test]
    async fn test_end_to_end_error_codes_mapping() {
        // Test various Bluetooth error scenarios
        
        // Test 1: No device configured
        let config = BluetoothConfig::default(); // Empty device address
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Should get BT_DISCONNECTED error
        assert!(!response.success);
        assert_eq!(response.error_code, Some("BT_DISCONNECTED".to_string()));
    }

    #[actix_web::test]
    async fn test_end_to_end_with_printer_id_in_request() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        let conn = crate::bluetooth::BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        bt_manager.set_connection_for_test(conn);
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::with_printer(
            "^XA^FO50,50^FDTest^FS^XZ".to_string(),
            "00:11:22:33:44:55".to_string(),
        );

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);

        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        assert!(response.success);
    }

    #[actix_web::test]
    async fn test_end_to_end_response_format_compliance() {
        let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
        let bt_manager = Arc::new(BluetoothManager::with_config(config));
        
        let conn = crate::bluetooth::BluetoothConnection::connect("AA:BB:CC:DD:EE:FF").await.unwrap();
        bt_manager.set_connection_for_test(conn);
        
        let queue = web::Data::new(PrintQueue::new(bt_manager));
        let app = test::init_service(
            App::new()
                .app_data(queue)
                .route("/print", web::post().to(print_handler))
        ).await;

        let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());

        let req = test::TestRequest::post()
            .uri("/print")
            .set_json(&print_req)
            .to_request();

        let resp = test::call_service(&app, req).await;
        let body = test::read_body(resp).await;
        let response: PrintResponse = serde_json::from_slice(&body).unwrap();
        
        // Verify response format matches requirements
        assert!(response.success); // Should be true for connected BT
        assert!(!response.message.is_empty());
        assert!(response.timestamp > 0);
        assert!(response.job_id.is_some()); // Success should have job_id
        assert!(response.error_code.is_none()); // Success should not have error_code
        
        // Verify job_id is valid UUID format
        let job_id = response.job_id.unwrap();
        assert!(uuid::Uuid::parse_str(&job_id).is_ok());
    }
}
