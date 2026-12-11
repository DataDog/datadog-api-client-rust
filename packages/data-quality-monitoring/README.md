# Data Quality Monitoring

`datadog-api-client-data-quality-monitoring`

## Description

Data Observability monitor runs.

Manage and run data observability monitors.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-data-quality-monitoring
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_data_quality_monitoring::datadogV2::api_data_observability::DataObservabilityAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_data_observability_monitor_run_status", true);
    let api = DataObservabilityAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.get_data_observability_monitor_run_status(run_id).await;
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
