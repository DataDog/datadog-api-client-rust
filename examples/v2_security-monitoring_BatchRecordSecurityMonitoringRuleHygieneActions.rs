// Record hygiene actions for a batch of rules returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionBatchItem;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionBatchRequest;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionBatchRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionBatchRequestData;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionBatchRequestType;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHygieneActionType;

#[tokio::main]
async fn main() {
    let body = SecurityMonitoringRuleHygieneActionBatchRequest::new(
        SecurityMonitoringRuleHygieneActionBatchRequestData::new(
            SecurityMonitoringRuleHygieneActionBatchRequestAttributes::new(vec![
                SecurityMonitoringRuleHygieneActionBatchItem::new(
                    SecurityMonitoringRuleHygieneActionType::NO_ACTION,
                    "def-000-ijp".to_string(),
                )
                .note("Cleared by the API spec test suite.".to_string()),
            ]),
            SecurityMonitoringRuleHygieneActionBatchRequestType::BATCH_RULE_HYGIENE_ACTION_REQUEST,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .batch_record_security_monitoring_rule_hygiene_actions(body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
