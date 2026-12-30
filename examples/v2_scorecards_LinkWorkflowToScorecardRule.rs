// Link a workflow to a rule returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_scorecards::ScorecardsAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // there is a valid "create_scorecard_rule" in the system
    let create_scorecard_rule_data_id = std::env::var("CREATE_SCORECARD_RULE_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.link_workflow_to_scorecard_rule", true);
    let api = ScorecardsAPI::with_config(configuration);
    let resp = api
        .link_workflow_to_scorecard_rule(
            create_scorecard_rule_data_id.clone(),
            Uuid::parse_str("9a3f1b2c-4d5e-4f60-8a7b-1c2d3e4f5a6b").expect("invalid UUID"),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
