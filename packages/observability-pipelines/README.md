# Observability Pipelines

`datadog-api-client-observability-pipelines`

## Description

Observability Pipelines configurations.

Observability Pipelines allows you to collect and process logs within your own infrastructure, and then route them to downstream integrations.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-observability-pipelines
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_observability_pipelines::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;
use datadog_api_client_observability_pipelines::datadogV2::api_observability_pipelines::ListPipelinesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ObservabilityPipelinesAPI::with_config(configuration);
    let resp = api.list_pipelines(ListPipelinesOptionalParams::default()).await;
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
