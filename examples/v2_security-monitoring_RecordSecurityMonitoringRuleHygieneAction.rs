// Record a rule's hygiene action returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionRequest;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionRequestData;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionResourceType;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionType;

#[tokio::main]
async fn main() {
    let body = SecurityMonitoringRuleHygieneActionRequest::new(
        SecurityMonitoringRuleHygieneActionRequestData::new(
            SecurityMonitoringRuleHygieneActionRequestAttributes::new(
                SecurityMonitoringRuleHygieneActionType::NO_ACTION,
            )
            .note("Cleared by the API spec test suite.".to_string()),
            SecurityMonitoringRuleHygieneActionResourceType::RULE_HYGIENE_ACTION,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .record_security_monitoring_rule_hygiene_action("def-000-ijp".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
