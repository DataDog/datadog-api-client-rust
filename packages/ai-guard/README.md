# AI Guard

`datadog-api-client-ai-guard`

## Description

Evaluation of LLM interactions for prompt injection, jailbreaks and other threats.

Evaluate LLM interactions for security threats such as prompt injection and jailbreak attempts.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-ai-guard
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_ai_guard::datadogV2::api_ai_guard::AIGuardAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.evaluate_ai_guard_request", true);
    let api = AIGuardAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.evaluate_ai_guard_request(body).await;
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
