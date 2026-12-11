# Security Findings

`datadog-api-client-security-findings`

## Description

Findings, triage, findings automation rules, vulnerabilities and SBOMs.

Search and triage security findings, create cases and tickets for them, and manage automation rules.

List vulnerabilities and vulnerable assets, get SBOMs, and import vulnerabilities from third-party scanners.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-security-findings
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_security_findings::datadogV2::api_security_findings::SecurityFindingsAPI;
use datadog_api_client_security_findings::datadogV2::api_security_findings::ListFindingsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_findings", true);
    let api = SecurityFindingsAPI::with_config(configuration);
    let resp = api.list_findings(ListFindingsOptionalParams::default()).await;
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
