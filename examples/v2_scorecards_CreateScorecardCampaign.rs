// Create a new campaign returns "Created" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_scorecards::ScorecardsAPI;
use datadog_api_client::datadogV2::model::CampaignPriority;
use datadog_api_client::datadogV2::model::CampaignType;
use datadog_api_client::datadogV2::model::CreateCampaignRequest;
use datadog_api_client::datadogV2::model::CreateCampaignRequestAttributes;
use datadog_api_client::datadogV2::model::CreateCampaignRequestData;
use datadog_api_client::datadogV2::model::ScorecardPolicyScope;
use datadog_api_client::datadogV2::model::ScorecardPolicyScopeEntry;

#[tokio::main]
async fn main() {
    // there is a valid "create_scorecard_rule" in the system
    let create_scorecard_rule_data_id = std::env::var("CREATE_SCORECARD_RULE_DATA_ID").unwrap();
    let body = CreateCampaignRequest::new(CreateCampaignRequestData::new(
        CreateCampaignRequestAttributes::new(
            "examplescorecard".to_string(),
            "Example-Scorecard".to_string(),
            "550e8400-e29b-41d4-a716-446655440000".to_string(),
            vec![create_scorecard_rule_data_id.clone()],
            DateTime::parse_from_rfc3339("2026-01-01T00:00:00+00:00")
                .expect("Failed to parse datetime")
                .with_timezone(&Utc),
        )
        .policy_scope(ScorecardPolicyScope::new(vec![
            ScorecardPolicyScopeEntry::new("service".to_string(), "*:*".to_string()),
        ]))
        .priority(CampaignPriority::HIGH),
        CampaignType::CAMPAIGN,
    ));
    let configuration = datadog::Configuration::new();
    let api = ScorecardsAPI::with_config(configuration);
    let resp = api.create_scorecard_campaign(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
