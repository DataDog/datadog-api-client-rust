# Experiments

`datadog-api-client-experiments`

## Description

Experiments, metrics, subject types, SQL models and protocols.

Create and manage experiments, metrics, subject types, SQL models, and protocols.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-experiments
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_experiments::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client_experiments::datadogV2::api_experiments::ListExperimentsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api.list_experiments(ListExperimentsOptionalParams::default()).await;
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
