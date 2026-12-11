# Test Optimization

`datadog-api-client-test-optimization`

## Description

Test events, Test Optimization settings and code coverage summaries.

Search or aggregate your CI Visibility test events over HTTP. See the [Test Visibility in Datadog page](https://docs.datadoghq.com/tests/) for more information.

Retrieve and analyze code coverage data from Code Coverage. See the [Code Coverage page](https://docs.datadoghq.com/code_coverage/) for more information.

Search and manage flaky tests through Test Optimization. See the [Test Optimization page](https://docs.datadoghq.com/tests/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-test-optimization
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_test_optimization::datadogV2::api_ci_visibility_tests::CIVisibilityTestsAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = CIVisibilityTestsAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.aggregate_ci_app_test_events(body).await;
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
