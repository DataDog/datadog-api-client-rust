# Bits AI

`datadog-api-client-bits-ai`

## Description

Bits AI SRE investigations, and Bits Security Analyst investigations of Cloud SIEM signals.

Use the Bits AI endpoints to retrieve AI-powered investigations.

Use the Bits Security Analyst endpoints to start investigations of your Cloud SIEM signals, find their
investigations, read an investigation's verdict and findings, and count investigations.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-bits-ai
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_bits_ai::datadogV2::api_bits_ai::BitsAIAPI;
use datadog_api_client_bits_ai::datadogV2::api_bits_ai::ListInvestigationsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = BitsAIAPI::with_config(configuration);
    let resp = api.list_investigations(ListInvestigationsOptionalParams::default()).await;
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
