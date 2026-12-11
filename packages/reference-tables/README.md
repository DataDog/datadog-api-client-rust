# Reference Tables

`datadog-api-client-reference-tables`

## Description

Reference tables and their rows.

View and manage Reference Tables in your organization.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-reference-tables
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_reference_tables::datadogV2::api_reference_tables::ReferenceTablesAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ReferenceTablesAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.batch_rows_query(body).await;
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
