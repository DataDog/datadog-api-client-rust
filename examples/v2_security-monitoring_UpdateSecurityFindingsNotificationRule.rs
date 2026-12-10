// Update a findings notification rule returns "Successfully updated the
// notification rule" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::FindingNotificationRuleAggregation;
use datadog_api_client::datadogV2::model::FindingNotificationRuleFindingType;
use datadog_api_client::datadogV2::model::FindingNotificationRuleManualRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRoutingMode;
use datadog_api_client::datadogV2::model::FindingNotificationRuleScope;
use datadog_api_client::datadogV2::model::FindingNotificationRuleType;
use datadog_api_client::datadogV2::model::UpdateFindingNotificationRuleAttributes;
use datadog_api_client::datadogV2::model::UpdateFindingNotificationRuleData;
use datadog_api_client::datadogV2::model::UpdateFindingNotificationRuleRequest;

#[tokio::main]
async fn main() {
    // there is a valid "valid_finding_notification_rule" in the system
    let valid_finding_notification_rule_data_id =
        std::env::var("VALID_FINDING_NOTIFICATION_RULE_DATA_ID").unwrap();
    let body = UpdateFindingNotificationRuleRequest::new(UpdateFindingNotificationRuleData::new(
        UpdateFindingNotificationRuleAttributes::new(
            FindingNotificationRuleAggregation::new(0),
            false,
            "Example-Security-Monitoring".to_string(),
            FindingNotificationRuleRouting::FindingNotificationRuleManualRouting(Box::new(
                FindingNotificationRuleManualRouting::new(
                    FindingNotificationRuleRoutingMode::MANUAL,
                    vec!["@email@email.com".to_string()],
                ),
            )),
            FindingNotificationRuleScope::new(vec![
                FindingNotificationRuleFindingType::MISCONFIGURATION,
            ])
            .query("env:staging".to_string()),
        ),
        valid_finding_notification_rule_data_id.clone(),
        FindingNotificationRuleType::NOTIFICATION_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_security_findings_notification_rule", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .update_security_findings_notification_rule(
            valid_finding_notification_rule_data_id.clone(),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
