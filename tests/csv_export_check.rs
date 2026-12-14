//! Throwaway check, not for merging: the generated client must return a
//! `text/csv` 200 response body as a String instead of decoding it as JSON.
//!
//! A local HTTP server answers one ExportFeatureFlagHistory request the way the
//! API does (status 200, `text/csv; charset=utf-8`), and the generated client is
//! pointed at it through the spec's `{protocol}://{name}` server.
use datadog_api_client::datadog::Configuration;
use datadog_api_client::datadogV2::api_feature_flags::{
    ExportFeatureFlagHistoryOptionalParams, FeatureFlagsAPI,
};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

const FLAG_ID: &str = "21f37795-0000-4000-8000-000000000000";
const CSV: &str = "Flag Version,Flag Name,Flag Key,Flag UUID,Action,User Name,User Email,User Type,Environment,Timestamp\n\
1,Example flag,example-flag,21f37795-0000-4000-8000-000000000000,Created,Zoë Example,zoe@example.com,user,,2026-12-12T22:16:18Z\n";

pub async fn run() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local server");
    let port = listener.local_addr().unwrap().port();
    let (requests, received) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("accept client request");
        let mut request = Vec::new();
        let mut chunk = [0u8; 4096];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let read = socket.read(&mut chunk).expect("read client request");
            if read == 0 {
                break;
            }
            request.extend_from_slice(&chunk[..read]);
        }
        requests
            .send(String::from_utf8_lossy(&request).to_string())
            .unwrap();
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/csv; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            CSV.len(),
            CSV
        );
        socket
            .write_all(response.as_bytes())
            .expect("write response");
    });

    let mut config = Configuration::new();
    config.server_index = 1;
    config.server_variables = HashMap::from([
        ("protocol".to_string(), "http".to_string()),
        ("name".to_string(), format!("127.0.0.1:{port}")),
    ]);
    config.set_retry(false, 0);
    let api = FeatureFlagsAPI::with_config(config);
    let result = api
        .export_feature_flag_history_with_http_info(
            ExportFeatureFlagHistoryOptionalParams::default()
                .feature_flag_id(uuid::Uuid::parse_str(FLAG_ID).unwrap()),
        )
        .await;

    let response = match result {
        Ok(response) => response,
        Err(error) => panic!("the generated client failed on a text/csv 200 response: {error:?}"),
    };
    let request = received
        .recv_timeout(Duration::from_secs(5))
        .expect("the local server saw no request");
    let request_line = request.lines().next().unwrap_or_default();
    let accept = request
        .lines()
        .find(|line| line.to_ascii_lowercase().starts_with("accept:"))
        .unwrap_or("accept: <none>");
    println!("=== CSV export check: request {request_line} ===");
    println!("=== CSV export check: client sent {accept} ===");
    assert!(
        request_line.starts_with(&format!(
            "GET /api/v2/feature-flags/history/export?feature_flag_id={FLAG_ID} "
        )),
        "unexpected request line: {request_line}"
    );

    // Control: the body is not JSON, so a client that decoded it as JSON would fail.
    let as_json = serde_json::from_str::<String>(CSV);
    assert!(as_json.is_err());
    println!(
        "=== CSV export check: control, decoding the body as JSON fails: {} ===",
        as_json.unwrap_err()
    );

    assert_eq!(response.status.as_u16(), 200);
    let entity = response.entity.expect("the response has no entity");
    assert_eq!(entity, CSV);
    println!(
        "=== CSV export check passed: status 200, entity is a String of {} bytes equal to the served CSV ===",
        entity.len()
    );
    print!("{entity}");
}
