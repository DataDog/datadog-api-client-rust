# APM

`datadog-api-client-apm`

## Description

Traces, spans, retention filters and span-based metrics.

Observe, troubleshoot, and improve cloud-scale applications with all telemetry in context

Manage configuration of [APM retention filters](https://app.datadoghq.com/apm/traces/retention-filters) for your organization. You need an API and application key with Admin rights to interact with this endpoint. See [retention filters](https://docs.datadoghq.com/tracing/trace_pipeline/trace_retention/#retention-filters) on the Trace Retention page for more information.

Retrieve full or pruned APM traces by trace ID.

Search and aggregate your spans from your Datadog platform over HTTP.

Manage configuration of [span-based metrics](https://app.datadoghq.com/apm/traces/generate-metrics) for your organization. See [Generate Metrics from Spans](https://docs.datadoghq.com/tracing/trace_pipeline/generate_metrics/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-apm
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_apm::datadogV2::api_apm::APMAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = APMAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.get_service_list(filter_env).await;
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
