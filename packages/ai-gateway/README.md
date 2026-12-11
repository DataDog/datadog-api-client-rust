# AI Gateway

`datadog-api-client-ai-gateway`

## Description

AI Gateway providers, routing, access, budgets, rate limits and data capture.

AI Gateway routes your applications' LLM requests to the model providers you connect, and
applies your organization's routing, access, spending, rate limit, and data capture rules.

These endpoints allow you to configure:

- Providers: the model providers your organization connects, and the models and pricing each offers.
- Routing rules: the named routes your applications call, and the models that serve each one.
- Access: inbound routing policies and model groups that decide who can use which models.
- Budgets and rate limits: spending caps and request limits, and their current usage.
- Data capture and governance: what request data is recorded, and organization-wide controls.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-ai-gateway
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_ai_gateway::datadogV2::api_ai_gateway::AIGatewayAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_ai_gateway_budgets", true);
    let api = AIGatewayAPI::with_config(configuration);
    let resp = api.list_ai_gateway_budgets().await;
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
