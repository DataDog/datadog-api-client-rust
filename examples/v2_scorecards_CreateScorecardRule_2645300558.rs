// Create a new rule returns "Created" response for a DDSQL rule
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_scorecards::ScorecardsAPI;
use datadog_api_client::datadogV2::model::CreateRuleRequest;
use datadog_api_client::datadogV2::model::CreateRuleRequestData;
use datadog_api_client::datadogV2::model::RuleAttributesRequest;
use datadog_api_client::datadogV2::model::RulePolicyType;
use datadog_api_client::datadogV2::model::RuleType;

#[tokio::main]
async fn main() {
    let body =
        CreateRuleRequest
        ::new().data(
            CreateRuleRequestData::new()
                .attributes(
                    RuleAttributesRequest::new()
                        .enabled(true)
                        .name("Example-Scorecard".to_string())
                        .policy_definition(
                            "SELECT 'service' AS entity_kind, service.name AS entity_key, CASE WHEN service.name IN (SELECT service_name FROM dd.service_deployments) THEN 'pass' ELSE 'fail' END AS state FROM dd.services AS service WHERE service.is_archived = FALSE AND service.name LIKE 'openapi-spec-test%'".to_string(),
                        )
                        .policy_type(RulePolicyType::DDSQL)
                        .scorecard_name("OpenAPI Spec Test Best Practices".to_string()),
                )
                .type_(RuleType::RULE),
        );
    let configuration = datadog::Configuration::new();
    let api = ScorecardsAPI::with_config(configuration);
    let resp = api.create_scorecard_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
