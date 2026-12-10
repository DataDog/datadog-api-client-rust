// Create a findings notification rule with dynamic routing returns "Successfully
// created the notification rule" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::CreateFindingNotificationRuleAttributes;
use datadog_api_client::datadogV2::model::CreateFindingNotificationRuleData;
use datadog_api_client::datadogV2::model::CreateFindingNotificationRuleRequest;
use datadog_api_client::datadogV2::model::FindingNotificationRuleAggregation;
use datadog_api_client::datadogV2::model::FindingNotificationRuleDynamicRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleFindingType;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRoutingMode;
use datadog_api_client::datadogV2::model::FindingNotificationRuleScope;
use datadog_api_client::datadogV2::model::FindingNotificationRuleType;

#[tokio::main]
async fn main() {
    let body = CreateFindingNotificationRuleRequest::new(CreateFindingNotificationRuleData::new(
        CreateFindingNotificationRuleAttributes::new(
            FindingNotificationRuleAggregation::new(0),
            "Example-Security-Monitoring".to_string(),
            FindingNotificationRuleRouting::FindingNotificationRuleDynamicRouting(Box::new(
                FindingNotificationRuleDynamicRouting::new(
                    "@slack-fallback".to_string(),
                    FindingNotificationRuleRoutingMode::DYNAMIC,
                ),
            )),
            FindingNotificationRuleScope::new(vec![
                FindingNotificationRuleFindingType::STATIC_CODE_VULNERABILITY,
            ])
            .query("@risk.has_exploit_available:true @severity:critical".to_string()),
        )
        .enabled(true),
        FindingNotificationRuleType::NOTIFICATION_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_findings_notification_rule", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.create_security_findings_notification_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
