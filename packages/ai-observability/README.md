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
use datadog_api_client_ai_observability::datadogV2::api_agent_observability::GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = AgentObservabilityAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.get_llm_obs_annotated_interactions_by_trace_i_ds(content_ids, GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams::default()).await;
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
