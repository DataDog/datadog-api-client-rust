// Remove a team owner from an issue returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_error_tracking::ErrorTrackingAPI;

#[tokio::main]
async fn main() {
    // there is a valid "issue" in the system
    let issue_id = std::env::var("ISSUE_ID").unwrap();

    // there is a valid "dd_team" in the system
    let dd_team_data_id = std::env::var("DD_TEAM_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_error_tracking_issue_team_owner", true);
    configuration.set_unstable_operation_enabled("v2.remove_error_tracking_issue_team_owner", true);
    let api = ErrorTrackingAPI::with_config(configuration);
    let resp = api
        .remove_error_tracking_issue_team_owner(issue_id.clone(), dd_team_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
