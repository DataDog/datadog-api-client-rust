# Cloud Provider Integrations

`datadog-api-client-cloud-integrations`

## Description

AWS, Azure, Google Cloud and Oracle Cloud integrations, including the Cloud Cost configuration of AWS accounts.

Configure your Datadog-AWS integration directly through the Datadog API.
For more information, see the [AWS integration page](https://docs.datadoghq.com/integrations/amazon_web_services).

Configure your Datadog-AWS-Logs integration directly through Datadog API.
For more information, see the [AWS integration page](https://docs.datadoghq.com/integrations/amazon_web_services/#log-collection).

Configure your Datadog-Google Cloud Platform (GCP) integration directly
through the Datadog API. Read more about the [Datadog-Google Cloud Platform integration](https://docs.datadoghq.com/integrations/google_cloud_platform).

Auto-generated tag OCI Integration

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-cloud-integrations
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_cloud_integrations::datadogV2::api_aws_integration::AWSIntegrationAPI;
use datadog_api_client_cloud_integrations::datadogV2::api_aws_integration::ListAWSAccountsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = AWSIntegrationAPI::with_config(configuration);
    let resp = api.list_aws_accounts(ListAWSAccountsOptionalParams::default()).await;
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
