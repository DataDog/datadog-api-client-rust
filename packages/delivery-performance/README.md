# Delivery Performance

`datadog-api-client-delivery-performance`

## Description

Deployment and incident events for DORA metrics, and AI Impact.

Search, send, or delete events for Delivery Performance (formerly DORA Metrics) to measure and improve your software delivery performance. See the [Delivery Performance page](https://docs.datadoghq.com/delivery_performance/) for more information.

**Note**: Delivery Performance is not available in the US1-FED site.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-delivery-performance
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_delivery_performance::datadogV2::api_delivery_performance::DeliveryPerformanceAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = DeliveryPerformanceAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.create_ai_impact_user_activity(body).await;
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
