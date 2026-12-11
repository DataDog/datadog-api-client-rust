# Multi-Organization

`datadog-api-client-multi-org`

## Description

Organization groups, memberships, policies, and connections between organizations.

Manage connections between organizations. Org connections allow for controlled sharing of data between different Datadog organizations. See the [Cross-Organization Visibiltiy](https://docs.datadoghq.com/account_management/org_settings/cross_org_visibility/) page for more information.

Manage organization groups, memberships, policies, policy overrides, and policy configurations.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-multi-org
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_multi_org::datadogV2::api_org_connections::OrgConnectionsAPI;
use datadog_api_client_multi_org::datadogV2::api_org_connections::ListOrgConnectionsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = OrgConnectionsAPI::with_config(configuration);
    let resp = api.list_org_connections(ListOrgConnectionsOptionalParams::default()).await;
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
