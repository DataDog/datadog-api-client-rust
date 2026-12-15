# Teams

`datadog-api-client-teams`

## Description

Teams, memberships, links and ownership.

View and manage teams within Datadog. See the [Teams page](https://docs.datadoghq.com/account_management/teams/) for more information.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-teams
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_teams::datadogV2::api_teams::TeamsAPI;
use datadog_api_client_teams::datadogV2::api_teams::ListTeamsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = TeamsAPI::with_config(configuration);
    let resp = api.list_teams(ListTeamsOptionalParams::default()).await;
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
