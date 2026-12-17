// Update a cloud integration account returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_integrations::CloudIntegrationsAPI;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountType;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountUpdateAttributes;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountUpdateData;
use datadog_api_client::datadogV2::model::CloudIntegrationAccountUpdateRequest;
use serde_json::Value;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = CloudIntegrationAccountUpdateRequest::new(
        CloudIntegrationAccountUpdateData::new(CloudIntegrationAccountType::ACCOUNT)
            .attributes(
                CloudIntegrationAccountUpdateAttributes::new()
                    .name("nebius-prod-renamed".to_string())
                    .secrets(BTreeMap::from([(
                        "access_token".to_string(),
                        Value::from("my-access-token"),
                    )]))
                    .settings(BTreeMap::from([(
                        "region".to_string(),
                        Value::from("us-1"),
                    )])),
            )
            .id("1af25599-a5ca-4885-9aca-f4b7ee3f7e01".to_string()),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_cloud_integration_account", true);
    let api = CloudIntegrationsAPI::with_config(configuration);
    let resp = api
        .update_cloud_integration_account("integration".to_string(), "account_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
