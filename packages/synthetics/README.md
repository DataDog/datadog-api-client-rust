# Synthetic Monitoring

`datadog-api-client-synthetics`

## Description

Synthetic tests, global variables, private locations, results and DEM journeys.

Manage Digital Experience Monitoring journeys.

Synthetic tests use simulated requests and actions so you can monitor the availability and performance of systems and applications. Datadog supports the following types of synthetic tests:
- [API tests](https://docs.datadoghq.com/synthetics/api_tests/)
- [Browser tests](https://docs.datadoghq.com/synthetics/browser_tests)
- [Network Path tests](https://docs.datadoghq.com/synthetics/network_path_tests/)
- [Mobile Application tests](https://docs.datadoghq.com/synthetics/mobile_app_testing)
You can use the Datadog API to create, manage, and organize tests and test suites programmatically.
For more information, see the [Synthetic Monitoring documentation](https://docs.datadoghq.com/synthetics/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-synthetics
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_synthetics::datadogV2::api_dem::DEMAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = DEMAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.create_journey(body).await;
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
