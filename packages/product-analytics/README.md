# Product Analytics

`datadog-api-client-product-analytics`

## Description

Product Analytics queries and audience management.

Send server-side events to Product Analytics. Server-Side Events Ingestion allows you to collect custom events
from any server-side source, and retains events for 15 months. Server-side events are helpful for understanding
causes of a funnel drop-off which are external to the client-side (for example, payment processing error).

Auto-generated tag Rum Audience Management

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-product-analytics
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_product_analytics::datadogV2::api_product_analytics::ProductAnalyticsAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ProductAnalyticsAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.submit_product_analytics_event(body).await;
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
