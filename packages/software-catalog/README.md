# Internal Developer Portal

`datadog-api-client-software-catalog`

## Description

Software catalog entities, service definitions, scorecards, entity integration configs and the API catalog.

Configure your API endpoints through the Datadog API.

Manage per-integration configurations for the Internal Developer Portal (IDP). These configurations control which external resources (for example, GitHub repositories, Jira projects, or PagerDuty services) are synced as entities into the Software Catalog.

API to create and update scorecard rules and outcomes. See [Scorecards](https://docs.datadoghq.com/service_catalog/scorecards) for more information.

API to create, update, retrieve and delete service definitions.
Note: Service Catalog [v3.0 schema](https://docs.datadoghq.com/service_catalog/service_definitions/v3-0/) has new API endpoints documented under [Software Catalog](https://docs.datadoghq.com/api/latest/software-catalog/). Use the following Service Definition endpoints for v2.2 and earlier.

API to create, update, retrieve, and delete Software Catalog entities.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-software-catalog
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_software_catalog::datadogV2::api_api_management::APIManagementAPI;
use datadog_api_client_software_catalog::datadogV2::api_api_management::ListAPIsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_apis", true);
    let api = APIManagementAPI::with_config(configuration);
    let resp = api.list_apis(ListAPIsOptionalParams::default()).await;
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
