// Create a cloud integration account returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_integrations::CloudIntegrationsAPI;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountCreateAttributes;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountCreateData;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountCreateRequest;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountType;
use serde_json::Value;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = CloudIntegrationAccountCreateRequest::new(CloudIntegrationAccountCreateData::new(
        CloudIntegrationAccountCreateAttributes::new(
            "nebius-prod".to_string(),
            BTreeMap::from([("access_token".to_string(), Value::from("my-access-token"))]),
            BTreeMap::from([("region".to_string(), Value::from("us-1"))]),
        ),
        CloudIntegrationAccountType::ACCOUNT,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_cloud_integration_account", true);
    let api = CloudIntegrationsAPI::with_config(configuration);
    let resp = api
        .create_cloud_integration_account("integration".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
