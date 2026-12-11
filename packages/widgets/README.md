# Saved Widgets

`datadog-api-client-widgets`

## Description

Saved widgets for reports and analytics, selected by experience type.

Create, read, update, and delete saved widgets. Widgets are reusable
visualization components stored independently from any dashboard or notebook,
partitioned by experience type and identified by a UUID.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-widgets
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_widgets::datadogV2::api_widgets::WidgetsAPI;
use datadog_api_client_widgets::datadogV2::api_widgets::SearchWidgetsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = WidgetsAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.search_widgets(experience_type, SearchWidgetsOptionalParams::default()).await;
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
