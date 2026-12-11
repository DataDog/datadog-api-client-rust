# Sensitive Data Scanner

`datadog-api-client-sensitive-data-scanner`

## Description

Scanning groups, rules and standard patterns.

Create, update, delete, and retrieve sensitive data scanner groups and rules. See the [Sensitive Data Scanner page](https://docs.datadoghq.com/sensitive_data_scanner/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-sensitive-data-scanner
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_sensitive_data_scanner::datadogV2::api_sensitive_data_scanner::SensitiveDataScannerAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = SensitiveDataScannerAPI::with_config(configuration);
    let resp = api.list_scanning_groups().await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
```

See the README of `datadog-api-client-core` for authentication, servers, unstable operations, proxies and retries.

## Author

support@datadoghq.com
