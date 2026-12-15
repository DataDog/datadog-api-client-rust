# Workload Protection

`datadog-api-client-workload-protection`

## Description

Workload Protection agent rules and policies.

Workload Protection monitors file, network, and process activity across your environment to detect real-time threats to your infrastructure. See [Workload Protection](https://docs.datadoghq.com/security/workload_protection/) for more information on setting up Workload Protection.

**Note**: The `/api/v2/security_monitoring/cloud_workload_security` endpoints are deprecated. Use the `/api/v2/remote_config/products/cws` endpoints on all sites, including US1-FED.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-workload-protection
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_workload_protection::datadogV2::api_csm_threats::CSMThreatsAPI;
use datadog_api_client_workload_protection::datadogV2::api_csm_threats::ListCSMThreatsAgentRulesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = CSMThreatsAPI::with_config(configuration);
    let resp = api.list_csm_threats_agent_rules(ListCSMThreatsAgentRulesOptionalParams::default()).await;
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
