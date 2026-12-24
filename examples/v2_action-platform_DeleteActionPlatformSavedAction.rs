// Delete a saved action returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_action_platform::ActionPlatformAPI;

#[tokio::main]
async fn main() {
    // there is a valid "saved_action" in the system
    let saved_action_data_id = std::env::var("SAVED_ACTION_DATA_ID").unwrap();
    let configuration = datadog::Configuration::new();
    let api = ActionPlatformAPI::with_config(configuration);
    let resp = api
        .delete_action_platform_saved_action(saved_action_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
