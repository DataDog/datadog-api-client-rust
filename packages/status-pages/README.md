# Status Pages

`datadog-api-client-status-pages`

## Description

Status pages, components, degradations, maintenances, their templates and email access policies.

Manage your status pages and communicate service disruptions to stakeholders via Datadog's API. See the [Status Pages documentation](https://docs.datadoghq.com/incident_response/status_pages/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-status-pages
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_status_pages::datadogV2::api_status_pages::StatusPagesAPI;
use datadog_api_client_status_pages::datadogV2::api_status_pages::ListStatusPagesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = StatusPagesAPI::with_config(configuration);
    let resp = api.list_status_pages(ListStatusPagesOptionalParams::default()).await;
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
