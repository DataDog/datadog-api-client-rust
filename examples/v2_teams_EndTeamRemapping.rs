// End a team remapping returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_teams::TeamsAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.end_team_remapping", true);
    let api = TeamsAPI::with_config(configuration);
    let resp = api
        .end_team_remapping(
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("invalid UUID"),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
