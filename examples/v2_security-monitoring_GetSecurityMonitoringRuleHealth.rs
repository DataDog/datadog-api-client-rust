// Get a rule's health returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::GetSecurityMonitoringRuleHealthOptionalParams;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;

#[tokio::main]
async fn main() {
    // there is a valid "rule_health" in the system
    let rule_health_attributes_ruleid = std::env::var("RULE_HEALTH_ATTRIBUTES_RULEID").unwrap();
    let configuration = datadog::Configuration::new();
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .get_security_monitoring_rule_health(
            rule_health_attributes_ruleid.clone(),
            GetSecurityMonitoringRuleHealthOptionalParams::default()
                .include_log_counts(true)
                .include_field_gates(true),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
