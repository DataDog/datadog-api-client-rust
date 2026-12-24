// Get an action bundle manifest
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_action_platform::ActionPlatformAPI;
use datadog_api_client::datadogV2::api_action_platform::GetActionPlatformBundleOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ActionPlatformAPI::with_config(configuration);
    let resp = api
        .get_action_platform_bundle(
            "com.datadoghq.http".to_string(),
            GetActionPlatformBundleOptionalParams::default().client("WORKFLOWS".to_string()),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
