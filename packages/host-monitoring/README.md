# Host Monitoring

`datadog-api-client-host-monitoring`

## Description

Hosts, host tags and processes.

The processes API allows you to query processes data for your organization. See the [Live Processes page](https://docs.datadoghq.com/infrastructure/process/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-host-monitoring
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_host_monitoring::datadogV2::api_processes::ProcessesAPI;
use datadog_api_client_host_monitoring::datadogV2::api_processes::ListProcessesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ProcessesAPI::with_config(configuration);
    let resp = api.list_processes(ListProcessesOptionalParams::default()).await;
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
