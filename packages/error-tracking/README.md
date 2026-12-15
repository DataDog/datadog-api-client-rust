# Error Tracking

`datadog-api-client-error-tracking`

## Description

Error Tracking issues.

View and manage issues within Error Tracking. See the [Error Tracking page](https://docs.datadoghq.com/error_tracking/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-error-tracking
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_error_tracking::datadogV2::api_error_tracking::ErrorTrackingAPI;
use datadog_api_client_error_tracking::datadogV2::api_error_tracking::ListErrorTrackingSkipReasonsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_error_tracking_skip_reasons", true);
    let api = ErrorTrackingAPI::with_config(configuration);
    let resp = api.list_error_tracking_skip_reasons(ListErrorTrackingSkipReasonsOptionalParams::default()).await;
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
