// Get the health of a batch of rules returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHealthBatchGetRequest;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHealthBatchGetRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHealthBatchGetRequestData;
use datadog_api_client::datadogV2::model::SecurityMonitoringRuleHealthBatchGetRequestType;

#[tokio::main]
async fn main() {
    // there is a valid "rule_health" in the system
    let rule_health_attributes_ruleid = std::env::var("RULE_HEALTH_ATTRIBUTES_RULEID").unwrap();
    let body = SecurityMonitoringRuleHealthBatchGetRequest::new(
        SecurityMonitoringRuleHealthBatchGetRequestData::new(
            SecurityMonitoringRuleHealthBatchGetRequestAttributes::new(vec![
                rule_health_attributes_ruleid.clone(),
            ]),
            SecurityMonitoringRuleHealthBatchGetRequestType::BATCH_GET_RULE_HEALTH_REQUEST,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api.batch_get_security_monitoring_rule_health(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
