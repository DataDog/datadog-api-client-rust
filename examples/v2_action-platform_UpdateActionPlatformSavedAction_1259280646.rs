// Updating a saved action selects the resource by its path identifier
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_action_platform::ActionPlatformAPI;
use datadog_api_client::datadogV2::model::ActionPlatformUpdateSavedActionRequest;
use datadog_api_client::datadogV2::model::ActionPlatformUpdateSavedActionRequestAttributes;
use datadog_api_client::datadogV2::model::ActionPlatformUpdateSavedActionRequestData;

#[tokio::main]
async fn main() {
    // there is a valid "saved_action" in the system
    let saved_action_data_id = std::env::var("SAVED_ACTION_DATA_ID").unwrap();
    let body = ActionPlatformUpdateSavedActionRequest::new(
        ActionPlatformUpdateSavedActionRequestData::new(
            ActionPlatformUpdateSavedActionRequestAttributes::new(
                "Updated saved action exampleactionplatform".to_string(),
            ),
            "saved_actions".to_string(),
        )
        .id("00000000-0000-0000-0000-000000000000".to_string()),
    );
    let configuration = datadog::Configuration::new();
    let api = ActionPlatformAPI::with_config(configuration);
    let resp = api
        .update_action_platform_saved_action(saved_action_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
