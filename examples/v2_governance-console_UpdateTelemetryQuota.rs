// Update a telemetry quota returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_governance_console::GovernanceConsoleAPI;
use datadog_api_client::datadogV2::model::TelemetryQuotaNotificationThreshold;
use datadog_api_client::datadogV2::model::TelemetryQuotaType;
use datadog_api_client::datadogV2::model::TelemetryQuotaUpdateAttributes;
use datadog_api_client::datadogV2::model::TelemetryQuotaUpdateData;
use datadog_api_client::datadogV2::model::TelemetryQuotaUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "telemetry_quota" in the system
    let telemetry_quota_data_id =
        uuid::Uuid::parse_str(&std::env::var("TELEMETRY_QUOTA_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body = TelemetryQuotaUpdateRequest::new(TelemetryQuotaUpdateData::new(
        TelemetryQuotaUpdateAttributes::new()
            .limit(999999999999)
            .name("Example-Governance-Console-updated".to_string())
            .notification_thresholds(vec![TelemetryQuotaNotificationThreshold::new(
                vec!["@test@example.com".to_string()],
                75,
            )]),
        telemetry_quota_data_id.clone(),
        TelemetryQuotaType::TELEMETRY_QUOTA,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_telemetry_quota", true);
    let api = GovernanceConsoleAPI::with_config(configuration);
    let resp = api
        .update_telemetry_quota(telemetry_quota_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
