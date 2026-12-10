// Delete a findings notification rule returns "Successfully deleted the
// notification rule" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;

#[tokio::main]
async fn main() {
    // there is a valid "valid_finding_notification_rule" in the system
    let valid_finding_notification_rule_data_id =
        std::env::var("VALID_FINDING_NOTIFICATION_RULE_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.delete_security_findings_notification_rule", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .delete_security_findings_notification_rule(valid_finding_notification_rule_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
