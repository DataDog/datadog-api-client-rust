# Cloud Cost Management

`datadog-api-client-cloud-cost-management`

## Description

Cloud cost configuration, budgets, tag pipelines, custom costs and optimization.

The Cloud Cost Management API allows you to set up, edit, and delete Cloud Cost Management accounts for AWS, Azure, and Google Cloud. You can query your cost data by using the [Metrics endpoint](https://docs.datadoghq.com/api/latest/metrics/#query-timeseries-data-across-multiple-products) and the `cloud_cost` data source. For more information, see the [Cloud Cost Management documentation](https://docs.datadoghq.com/cloud_cost_management/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-cloud-cost-management
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_cloud_cost_management::datadogV2::api_cloud_cost_management::CloudCostManagementAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = CloudCostManagementAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.get_cost_account_filters(cloud_account_id).await;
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
