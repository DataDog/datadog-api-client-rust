# Code Security

`datadog-api-client-code-security`

## Description

Static analysis rulesets and analysis server.

Manage the configuration of Code Security, such as custom IaC (Infrastructure as Code) rules written in Rego.
See [Code Security](https://docs.datadoghq.com/security/code_security/) for more information.

API for static analysis

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-code-security
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_code_security::datadogV2::api_code_security::CodeSecurityAPI;
use datadog_api_client_code_security::datadogV2::api_code_security::ListSecurityIaCCustomRulesOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_security_ia_c_custom_rules", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api.list_security_ia_c_custom_rules(ListSecurityIaCCustomRulesOptionalParams::default()).await;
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
