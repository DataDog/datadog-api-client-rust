# Monitors

`datadog-api-client-monitors`

## Description

Monitors, monitor settings and downtimes.

[Downtiming](https://docs.datadoghq.com/monitors/notify/downtimes) gives
you greater control over monitor notifications by allowing you to globally exclude
scopes from alerting. Downtime settings, which can be scheduled with start and
end times, prevent all alerting related to specified Datadog tags.

[Monitors](https://docs.datadoghq.com/monitors) allow you to watch a metric or check that you care about and
notifies your team when a defined threshold has exceeded.

For more information, see [Creating Monitors](https://docs.datadoghq.com/monitors/create/types/) and
[Tag Policies](https://docs.datadoghq.com/monitors/settings/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-monitors
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_monitors::datadogV2::api_downtimes::DowntimesAPI;
use datadog_api_client_monitors::datadogV2::api_downtimes::ListDowntimesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = DowntimesAPI::with_config(configuration);
    let resp = api.list_downtimes(ListDowntimesOptionalParams::default()).await;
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
