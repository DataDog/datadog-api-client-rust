# Service Level Objectives

`datadog-api-client-service-level-objectives`

## Description

Service level objectives and SLO corrections.

[Service Level Objectives](https://docs.datadoghq.com/monitors/service_level_objectives/#configuration)
(SLOs) are a key part of the site reliability engineering toolkit.
SLOs provide a framework for defining clear targets around application performance,
which ultimately help teams provide a consistent customer experience,
balance feature development with platform stability,
and improve communication with internal and external users.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-service-level-objectives
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_service_level_objectives::datadogV2::api_service_level_objectives::ServiceLevelObjectivesAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_slo_report_job", true);
    let api = ServiceLevelObjectivesAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.create_slo_report_job(body).await;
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
