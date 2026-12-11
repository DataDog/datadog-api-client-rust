# Feature Flags

`datadog-api-client-feature-flags`

## Description

Feature flags, environments and allocations.

Manage feature flags, environments, and approval suggestions.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-feature-flags
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_feature_flags::datadogV2::api_feature_flags::FeatureFlagsAPI;
use datadog_api_client_feature_flags::datadogV2::api_feature_flags::ListFeatureFlagsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = FeatureFlagsAPI::with_config(configuration);
    let resp = api.list_feature_flags(ListFeatureFlagsOptionalParams::default()).await;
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
