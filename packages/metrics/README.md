# Metrics

`datadog-api-client-metrics`

## Description

Metric submission, queries, metadata, tag configurations and service checks.

The metrics endpoint allows you to:

- Post metrics data so it can be graphed on Datadog’s dashboards
- Query metrics from any time period (timeseries and scalar)
- Modify tag configurations for metrics
- View tags and volumes for metrics

**Note**: A graph can only contain a set number of points
and as the timeframe over which a metric is viewed increases,
aggregation between points occurs to stay below that set number.

The Post, Patch, and Delete `manage_tags` API methods can only be performed by
a user who has the `Manage Tags for Metrics` permission.

See the [Metrics page](https://docs.datadoghq.com/metrics/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-metrics
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_metrics::datadogV2::api_metrics::MetricsAPI;
use datadog_api_client_metrics::datadogV2::api_metrics::ListTagConfigurationsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = MetricsAPI::with_config(configuration);
    let resp = api.list_tag_configurations(ListTagConfigurationsOptionalParams::default()).await;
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
