# Deployment Gates

`datadog-api-client-deployment-gates`

## Description

Deployment gates and their rules and evaluations.

Manage Deployment Gates using this API to reduce the likelihood and impact of incidents caused by deployments. See the [Deployment Gates documentation](https://docs.datadoghq.com/deployment_gates/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-deployment-gates
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_deployment_gates::datadogV2::api_deployment_gates::DeploymentGatesAPI;
use datadog_api_client_deployment_gates::datadogV2::api_deployment_gates::ListDeploymentGatesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = DeploymentGatesAPI::with_config(configuration);
    let resp = api.list_deployment_gates(ListDeploymentGatesOptionalParams::default()).await;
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
