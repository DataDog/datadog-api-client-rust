// Send a findings notification preview returns "Successfully sent the
// notification preview" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::FindingNotificationRuleAggregation;
use datadog_api_client::datadogV2::model::FindingNotificationRuleFindingType;
use datadog_api_client::datadogV2::model::FindingNotificationRuleManualRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRouting;
use datadog_api_client::datadogV2::model::FindingNotificationRuleRoutingMode;
use datadog_api_client::datadogV2::model::FindingNotificationRuleScope;
use datadog_api_client::datadogV2::model::FindingNotificationRuleType;
use datadog_api_client::datadogV2::model::PreviewFindingNotificationRuleAttributes;
use datadog_api_client::datadogV2::model::PreviewFindingNotificationRuleData;
use datadog_api_client::datadogV2::model::PreviewFindingNotificationRuleRequest;

#[tokio::main]
async fn main() {
    let body = PreviewFindingNotificationRuleRequest::new(PreviewFindingNotificationRuleData::new(
        PreviewFindingNotificationRuleAttributes::new(
            FindingNotificationRuleAggregation::new(86400000),
            FindingNotificationRuleRouting::FindingNotificationRuleManualRouting(Box::new(
                FindingNotificationRuleManualRouting::new(
                    FindingNotificationRuleRoutingMode::MANUAL,
                    vec!["@slack-test".to_string()],
                ),
            )),
            FindingNotificationRuleScope::new(vec![
                FindingNotificationRuleFindingType::MISCONFIGURATION,
            ])
            .query("@severity:critical env:prod".to_string()),
        )
        .name("Rule 1".to_string()),
        FindingNotificationRuleType::NOTIFICATION_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.send_security_findings_notification_preview", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.send_security_findings_notification_preview(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
