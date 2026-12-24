// Create a saved action returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_action_platform::ActionPlatformAPI;
use datadog_api_client::datadogV2::model::ActionPlatformCreateSavedActionRequest;
use datadog_api_client::datadogV2::model::ActionPlatformCreateSavedActionRequestAttributes;
use datadog_api_client::datadogV2::model::ActionPlatformCreateSavedActionRequestData;
use datadog_api_client::datadogV2::model::ActionPlatformSavedActionAttributesVisibility;
use datadog_api_client::datadogV2::model::ActionPlatformSavedActionInput;
use datadog_api_client::datadogV2::model::ActionPlatformSavedActionRequestSnippet;

#[tokio::main]
async fn main() {
    let body = ActionPlatformCreateSavedActionRequest::new(
        ActionPlatformCreateSavedActionRequestData::new(
            ActionPlatformCreateSavedActionRequestAttributes::new(
                "HTTP request".to_string(),
                "com.datadoghq.http.request".to_string(),
                "HTTP request".to_string(),
                ActionPlatformSavedActionRequestSnippet::new()
                    .action_inputs(vec![
                        ActionPlatformSavedActionInput::new().name("url".to_string())
                    ])
                    .connection_id("example".to_string()),
                ActionPlatformSavedActionAttributesVisibility::USER,
            )
            .description("example".to_string()),
            "snippets".to_string(),
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = ActionPlatformAPI::with_config(configuration);
    let resp = api.create_action_platform_saved_action(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
