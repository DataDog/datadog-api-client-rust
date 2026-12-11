# Container Monitoring

`datadog-api-client-containers`

## Description

Containers and container images.

The Container Images API allows you to query Container Image data for your organization. See the [Container Images View page](https://docs.datadoghq.com/infrastructure/containers/container_images/) for more information.

The Containers API allows you to query container data for your organization.
See the [Container Monitoring page](https://docs.datadoghq.com/containers/) for more information.

Read periodic instance type recommendations for Kubernetes clusters.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-containers
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_containers::datadogV2::api_container_images::ContainerImagesAPI;
use datadog_api_client_containers::datadogV2::api_container_images::ListContainerImagesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ContainerImagesAPI::with_config(configuration);
    let resp = api.list_container_images(ListContainerImagesOptionalParams::default()).await;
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
