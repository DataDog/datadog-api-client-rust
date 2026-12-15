# Notebooks

`datadog-api-client-notebooks`

## Description

Notebooks.

Interact with your notebooks through the API to make it easier to organize, find, and
share all of your notebooks with your team and organization. For more information, see the
[Notebooks documentation](https://docs.datadoghq.com/notebooks/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-notebooks
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_notebooks::datadogV1::api_notebooks::NotebooksAPI;
use datadog_api_client_notebooks::datadogV1::api_notebooks::ListNotebooksOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = NotebooksAPI::with_config(configuration);
    let resp = api.list_notebooks(ListNotebooksOptionalParams::default()).await;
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
