# Security Detection

`datadog-api-client-security-detection`

## Description

Detection rules, signals, suppressions, security filters, notification rules, historical detections, entity risk scores and threat intelligence.

Retrieves security risk scores for entities in your organization.

Create and manage your security rules, signals, filters, and more. See the [Datadog Security page](https://docs.datadoghq.com/security/) for more information.

Ingest and manage threat intelligence data for security enrichment and investigation.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-security-detection
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_security_detection::datadogV2::api_entity_risk_scores::EntityRiskScoresAPI;
use datadog_api_client_security_detection::datadogV2::api_entity_risk_scores::ListEntityRiskScoresOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_entity_risk_scores", true);
    let api = EntityRiskScoresAPI::with_config(configuration);
    let resp = api.list_entity_risk_scores(ListEntityRiskScoresOptionalParams::default()).await;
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
