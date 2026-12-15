# Storage Management

`datadog-api-client-storage-management`

## Description

Storage inventory sync configurations.

Enable Storage Management for S3 buckets, GCS buckets, and Azure containers. Each configuration registers the destination that holds inventory reports for the storage being monitored.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-storage-management
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_storage_management::datadogV2::api_storage_management::StorageManagementAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = StorageManagementAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.upsert_sync_config(body).await;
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
