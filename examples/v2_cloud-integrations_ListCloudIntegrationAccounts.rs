// List cloud integration accounts returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_integrations::CloudIntegrationsAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_cloud_integration_accounts", true);
    let api = CloudIntegrationsAPI::with_config(configuration);
    let resp = api
        .list_cloud_integration_accounts("integration".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
