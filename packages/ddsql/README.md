# DDSQL

`datadog-api-client-ddsql`

## Description

DDSQL tabular queries.

Execute DDSQL queries against the Datadog data catalog and poll for their results.
Queries are dispatched asynchronously: the initial request may return a `running` state with
a `query_id`, and clients poll the fetch endpoint until the response transitions to
`completed` with a column-major result set.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-ddsql
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_ddsql::datadogV2::api_ddsql::DDSQLAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = DDSQLAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.execute_ddsql_tabular_query(body).await;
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
