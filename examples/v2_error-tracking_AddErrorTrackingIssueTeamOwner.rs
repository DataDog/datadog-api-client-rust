// Add a team owner to an issue returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_error_tracking::ErrorTrackingAPI;
use datadog_api_client::datadogV2::model::IssueAddTeamOwnerRequest;
use datadog_api_client::datadogV2::model::IssueAddTeamOwnerRequestData;
use datadog_api_client::datadogV2::model::IssueTeamType;

#[tokio::main]
async fn main() {
    // there is a valid "issue" in the system
    let issue_id = std::env::var("ISSUE_ID").unwrap();

    // there is a valid "dd_team" in the system
    let dd_team_data_id = std::env::var("DD_TEAM_DATA_ID").unwrap();
    let body = IssueAddTeamOwnerRequest::new(IssueAddTeamOwnerRequestData::new(
        dd_team_data_id.clone(),
        IssueTeamType::TEAM,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.add_error_tracking_issue_team_owner", true);
    let api = ErrorTrackingAPI::with_config(configuration);
    let resp = api
        .add_error_tracking_issue_team_owner(issue_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
