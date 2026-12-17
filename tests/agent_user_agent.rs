// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use datadog_api_client::datadog::{APIKey, Configuration};
use datadog_api_client::datadogV1::api_authentication::AuthenticationAPI;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

#[test]
fn sends_claude_code_user_agent() {
    // The SDK caches its default user agent. This integration test runs in its own process.
    std::env::set_var("CLAUDECODE", "1");

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut lines = BufReader::new(&stream).lines();
        assert_eq!(
            lines.next().unwrap().unwrap(),
            "GET /api/v1/validate HTTP/1.1"
        );
        let user_agent = lines
            .map(Result::unwrap)
            .take_while(|line| !line.is_empty())
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("User-Agent")
                    .then(|| value.trim().to_owned())
            });
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 14\r\nConnection: close\r\n\r\n{\"valid\":true}")
            .unwrap();
        user_agent
    });

    let mut config = Configuration::new();
    config.server_index = 1;
    config
        .server_variables
        .insert("protocol".into(), "http".into());
    config
        .server_variables
        .insert("name".into(), address.to_string());
    config.set_auth_key(
        "apiKeyAuth",
        APIKey {
            key: "test-key".into(),
            prefix: String::new(),
        },
    );
    let api = AuthenticationAPI::with_config(config);
    let response = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async { tokio::time::timeout(Duration::from_secs(10), api.validate()).await })
        .unwrap()
        .unwrap();

    assert_eq!(response.valid, Some(true));
    let user_agent = server
        .join()
        .unwrap()
        .expect("expected a User-Agent header");
    assert!(
        user_agent.ends_with("; ai-agent claude-code)"),
        "User-Agent: {user_agent}"
    );
}
