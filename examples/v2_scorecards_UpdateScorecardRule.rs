// Update an existing scorecard rule returns "Rule updated successfully" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_scorecards::ScorecardsAPI;
use datadog_api_client::datadogV2::model::RuleAttributesRequest;
use datadog_api_client::datadogV2::model::RulePolicyType;
use datadog_api_client::datadogV2::model::RuleType;
use datadog_api_client::datadogV2::model::ScorecardPolicyScope;
use datadog_api_client::datadogV2::model::ScorecardPolicyScopeEntry;
use datadog_api_client::datadogV2::model::UpdateRuleRequest;
use datadog_api_client::datadogV2::model::UpdateRuleRequestData;

#[tokio::main]
async fn main() {
    let body =
        UpdateRuleRequest
        ::new().data(
            UpdateRuleRequestData::new()
                .attributes(
                    RuleAttributesRequest::new()
                        .enabled(true)
                        .level(2)
                        .name("Team Defined".to_string())
                        .policy_definition(
                            "SELECT 'service' AS entity_kind, service.name AS entity_key, CASE WHEN service.name IN (SELECT service_name FROM dd.service_deployments) THEN 'pass' ELSE 'fail' END AS state FROM dd.services AS service WHERE service.is_archived = FALSE".to_string(),
                        )
                        .policy_scope(
                            ScorecardPolicyScope::new(
                                vec![
                                    ScorecardPolicyScopeEntry::new("service".to_string(), "team:my-team".to_string())
                                ],
                            ),
                        )
                        .policy_type(RulePolicyType::DDSQL)
                        .scorecard_id("q8MQxk8TCqrHnWkp".to_string())
                        .scorecard_name("Deployments automated via Deployment Trains".to_string()),
                )
                .type_(RuleType::RULE),
        );
    let configuration = datadog::Configuration::new();
    let api = ScorecardsAPI::with_config(configuration);
    let resp = api.update_scorecard_rule("rule_id".to_string(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
