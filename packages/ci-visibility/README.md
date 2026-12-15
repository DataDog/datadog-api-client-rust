# CI Visibility

`datadog-api-client-ci-visibility`

## Description

CI pipelines, pipeline events, GitHub accounts and CI job logs.

Manage CI Visibility opt-in status for your GitHub accounts and repositories. See the
[CI Visibility GitHub Actions setup page](https://docs.datadoghq.com/continuous_integration/pipelines/github/)
for more information.

Send CI job logs over HTTP for CI Visibility.

Search or aggregate your CI Visibility pipeline events and send them to your Datadog site over HTTP. See the [CI Pipeline Visibility in Datadog page](https://docs.datadoghq.com/continuous_integration/pipelines/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-ci-visibility
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_ci_visibility::datadogV2::api_ci_visibility_git_hub_accounts::CIVisibilityGitHubAccountsAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = CIVisibilityGitHubAccountsAPI::with_config(configuration);
    let resp = api.list_ci_app_git_hub_accounts().await;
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
