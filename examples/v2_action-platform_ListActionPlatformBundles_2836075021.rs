// ListActionPlatformBundles returns a collection
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_action_platform::ActionPlatformAPI;
use datadog_api_client::datadogV2::api_action_platform::ListActionPlatformBundlesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ActionPlatformAPI::with_config(configuration);
    let resp = api
        .list_action_platform_bundles(ListActionPlatformBundlesOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
