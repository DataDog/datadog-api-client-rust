# Agent Observability

`datadog-api-client-ai-observability`

## Description

LLM and agent observability and Model Lab experiment tracking.

Manage Agent Observability spans, data, projects, datasets, dataset records, experiments, prompts, and annotations.

Manage Model Lab projects, runs, artifacts, and facets for ML experiment tracking.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-ai-observability
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_ai_observability::datadogV2::api_agent_observability::AgentObservabilityAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_llm_obs_custom_eval_configs", true);
    let api = AgentObservabilityAPI::with_config(configuration);
    let resp = api.list_llm_obs_custom_eval_configs().await;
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
