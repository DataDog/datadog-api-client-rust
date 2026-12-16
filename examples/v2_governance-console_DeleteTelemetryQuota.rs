// Delete a telemetry quota returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_governance_console::GovernanceConsoleAPI;

#[tokio::main]
async fn main() {
    // there is a valid "telemetry_quota" in the system
    let telemetry_quota_data_id =
        uuid::Uuid::parse_str(&std::env::var("TELEMETRY_QUOTA_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_telemetry_quota", true);
    let api = GovernanceConsoleAPI::with_config(configuration);
    let resp = api
        .delete_telemetry_quota(telemetry_quota_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
