// Performance tests for the Rust Print Agent
// These tests measure latency, throughput, and resource usage
// Requirements: 8.1, 8.2, 8.3, 8.4, 8.5, 7.6

use rust_agent::bluetooth::{BluetoothManager, BluetoothConfig};
use rust_agent::models::PrintRequest;
use rust_agent::queue::PrintQueue;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Test: Measure print request latency
/// Requirement: 8.1, 8.2
/// Target: < 500ms from request to Bluetooth transmission
#[tokio::test]
async fn test_print_request_latency() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    
    let start = Instant::now();
    let response = queue.submit(print_req).await.unwrap();
    let elapsed = start.elapsed();
    
    println!("Print request latency: {:?}", elapsed);
    
    // Verify response was generated
    assert!(response.timestamp > 0);
    
    // Target: < 500ms (even without actual BT connection, processing should be fast)
    assert!(
        elapsed < Duration::from_millis(500),
        "Print request took {:?}, expected < 500ms",
        elapsed
    );
}

/// Test: Measure request processing start time
/// Requirement: 8.1
/// Target: < 100ms to start processing
#[tokio::test]
async fn test_request_processing_start_time() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    
    let start = Instant::now();
    let _response = queue.submit(print_req).await.unwrap();
    let elapsed = start.elapsed();
    
    println!("Request processing start time: {:?}", elapsed);
    
    // Target: < 100ms to start processing
    assert!(
        elapsed < Duration::from_millis(100),
        "Request processing took {:?} to start, expected < 100ms",
        elapsed
    );
}

/// Test: Stress test with 100 consecutive requests
/// Requirement: 8.2, 8.5
#[tokio::test]
async fn test_stress_100_consecutive_requests() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let start = Instant::now();
    let mut latencies = vec![];
    
    for i in 0..100 {
        let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel{}^FS^XZ", i));
        
        let req_start = Instant::now();
        let response = queue.submit(print_req).await.unwrap();
        let req_elapsed = req_start.elapsed();
        
        latencies.push(req_elapsed);
        
        // Verify response
        assert!(response.timestamp > 0);
    }
    
    let total_elapsed = start.elapsed();
    
    // Calculate statistics
    let avg_latency = latencies.iter().sum::<Duration>() / latencies.len() as u32;
    let max_latency = latencies.iter().max().unwrap();
    let min_latency = latencies.iter().min().unwrap();
    
    println!("Stress test results (100 requests):");
    println!("  Total time: {:?}", total_elapsed);
    println!("  Average latency: {:?}", avg_latency);
    println!("  Min latency: {:?}", min_latency);
    println!("  Max latency: {:?}", max_latency);
    println!("  Throughput: {:.2} req/s", 100.0 / total_elapsed.as_secs_f64());
    
    // Verify stable performance (max latency should not degrade significantly)
    assert!(
        *max_latency < Duration::from_secs(1),
        "Max latency {:?} exceeded 1 second",
        max_latency
    );
    
    // Average should be well under target
    assert!(
        avg_latency < Duration::from_millis(500),
        "Average latency {:?} exceeded 500ms",
        avg_latency
    );
}

/// Test: Concurrent request handling performance
/// Requirement: 8.2, 8.5
#[tokio::test]
async fn test_concurrent_request_performance() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let start = Instant::now();
    let mut handles = vec![];
    
    // Submit 50 concurrent requests
    for i in 0..50 {
        let queue_clone = queue.clone();
        let handle = tokio::spawn(async move {
            let print_req = PrintRequest::new(format!("^XA^FO50,50^FDTest{}^FS^XZ", i));
            let req_start = Instant::now();
            let response = queue_clone.submit(print_req).await.unwrap();
            let req_elapsed = req_start.elapsed();
            (response, req_elapsed)
        });
        handles.push(handle);
    }

    // Wait for all requests to complete
    let mut results = vec![];
    for handle in handles {
        let (response, latency) = handle.await.unwrap();
        results.push((response, latency));
    }

    let total_elapsed = start.elapsed();
    
    // Calculate statistics
    let latencies: Vec<Duration> = results.iter().map(|(_, l)| *l).collect();
    let avg_latency = latencies.iter().sum::<Duration>() / latencies.len() as u32;
    let max_latency = latencies.iter().max().unwrap();
    
    println!("Concurrent test results (50 requests):");
    println!("  Total time: {:?}", total_elapsed);
    println!("  Average latency: {:?}", avg_latency);
    println!("  Max latency: {:?}", max_latency);
    println!("  Throughput: {:.2} req/s", 50.0 / total_elapsed.as_secs_f64());
    
    // All requests should complete
    assert_eq!(results.len(), 50);
    
    // Performance should remain reasonable under concurrent load
    assert!(
        *max_latency < Duration::from_secs(2),
        "Max latency {:?} exceeded 2 seconds under concurrent load",
        max_latency
    );
}

/// Test: Memory usage remains stable
/// Requirement: 8.3, 8.4
/// Target: < 50MB idle memory usage
#[tokio::test]
async fn test_memory_usage_stability() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    // Process multiple requests to simulate usage
    for i in 0..100 {
        let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel{}^FS^XZ", i));
        let _response = queue.submit(print_req).await.unwrap();
    }

    // Note: Actual memory measurement would require platform-specific APIs
    // This test verifies that the system continues to function after many requests
    // indicating no obvious memory leaks
    
    // Verify system is still responsive
    let print_req = PrintRequest::new("^XA^FO50,50^FDTest^FS^XZ".to_string());
    let start = Instant::now();
    let response = queue.submit(print_req).await.unwrap();
    let elapsed = start.elapsed();
    
    println!("Post-stress response time: {:?}", elapsed);
    
    // System should still be responsive
    assert!(response.timestamp > 0);
    assert!(
        elapsed < Duration::from_millis(500),
        "System degraded after stress, took {:?}",
        elapsed
    );
}

/// Test: Long-running stability simulation
/// Requirement: 7.6
/// Simulates 24-hour operation with periodic requests
#[tokio::test]
async fn test_long_running_stability_simulation() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    // Simulate periodic requests over time
    // (In real test, this would run for 24 hours; here we simulate with many requests)
    let num_requests = 1000; // Simulating 1000 requests over "time"
    
    let start = Instant::now();
    let mut latencies = vec![];
    
    for i in 0..num_requests {
        let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel{}^FS^XZ", i));
        
        let req_start = Instant::now();
        let response = queue.submit(print_req).await.unwrap();
        let req_elapsed = req_start.elapsed();
        
        latencies.push(req_elapsed);
        
        // Verify response
        assert!(response.timestamp > 0);
        
        // Small delay to simulate real-world usage pattern
        if i % 100 == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
    
    let total_elapsed = start.elapsed();
    
    // Analyze performance over time
    let first_100: Duration = latencies[0..100].iter().sum::<Duration>() / 100;
    let last_100: Duration = latencies[num_requests-100..num_requests].iter().sum::<Duration>() / 100;
    
    println!("Long-running stability test ({} requests):", num_requests);
    println!("  Total time: {:?}", total_elapsed);
    println!("  First 100 avg latency: {:?}", first_100);
    println!("  Last 100 avg latency: {:?}", last_100);
    println!("  Performance degradation: {:.2}%", 
             ((last_100.as_secs_f64() - first_100.as_secs_f64()) / first_100.as_secs_f64()) * 100.0);
    
    // Performance should not degrade significantly over time
    // Allow up to 50% degradation (which would indicate potential issues)
    let degradation_ratio = last_100.as_secs_f64() / first_100.as_secs_f64();
    assert!(
        degradation_ratio < 1.5,
        "Performance degraded by {:.2}x, indicating potential memory leak or resource exhaustion",
        degradation_ratio
    );
}

/// Test: Request validation performance
/// Requirement: 8.1
#[test]
fn test_request_validation_performance() {
    let iterations = 10000;
    
    let start = Instant::now();
    for i in 0..iterations {
        let req = PrintRequest::new(format!("^XA^FO50,50^FDTest{}^FS^XZ", i));
        assert!(req.is_valid());
    }
    let elapsed = start.elapsed();
    
    let avg_time = elapsed / iterations;
    
    println!("Request validation performance:");
    println!("  {} validations in {:?}", iterations, elapsed);
    println!("  Average: {:?} per validation", avg_time);
    
    // Validation should be extremely fast (< 1μs per validation)
    assert!(
        avg_time < Duration::from_micros(1),
        "Validation too slow: {:?} per request",
        avg_time
    );
}

/// Test: Response serialization performance
/// Requirement: 8.1
#[test]
fn test_response_serialization_performance() {
    use rust_agent::models::PrintResponse;
    
    let iterations = 10000;
    let response = PrintResponse::success("Print completed successfully".to_string());
    
    let start = Instant::now();
    for _ in 0..iterations {
        let _json = serde_json::to_string(&response).unwrap();
    }
    let elapsed = start.elapsed();
    
    let avg_time = elapsed / iterations;
    
    println!("Response serialization performance:");
    println!("  {} serializations in {:?}", iterations, elapsed);
    println!("  Average: {:?} per serialization", avg_time);
    
    // Serialization should be fast (< 10μs per serialization)
    assert!(
        avg_time < Duration::from_micros(10),
        "Serialization too slow: {:?} per response",
        avg_time
    );
}

/// Test: Queue throughput under sustained load
/// Requirement: 8.2, 8.5
#[tokio::test]
async fn test_queue_throughput() {
    let config = BluetoothConfig::with_device("AA:BB:CC:DD:EE:FF".to_string());
    let bt_manager = Arc::new(BluetoothManager::with_config(config));
    let queue = PrintQueue::new(bt_manager);

    let num_requests = 500;
    let start = Instant::now();
    
    for i in 0..num_requests {
        let print_req = PrintRequest::new(format!("^XA^FO50,50^FDLabel{}^FS^XZ", i));
        let _response = queue.submit(print_req).await.unwrap();
    }
    
    let elapsed = start.elapsed();
    let throughput = num_requests as f64 / elapsed.as_secs_f64();
    
    println!("Queue throughput test:");
    println!("  {} requests in {:?}", num_requests, elapsed);
    println!("  Throughput: {:.2} req/s", throughput);
    println!("  Average latency: {:?}", elapsed / num_requests);
    
    // Should maintain reasonable throughput
    // Even without actual BT, queue processing should be fast
    assert!(
        throughput > 100.0,
        "Throughput too low: {:.2} req/s, expected > 100 req/s",
        throughput
    );
}
