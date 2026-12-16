// Create a telemetry quota returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_governance_console::GovernanceConsoleAPI;
use datadog_api_client::datadogV2::model::TelemetryQuotaCreateAttributes;
use datadog_api_client::datadogV2::model::TelemetryQuotaCreateData;
use datadog_api_client::datadogV2::model::TelemetryQuotaCreateRequest;
use datadog_api_client::datadogV2::model::TelemetryQuotaGranularity;
use datadog_api_client::datadogV2::model::TelemetryQuotaNotificationThreshold;
use datadog_api_client::datadogV2::model::TelemetryQuotaOrigin;
use datadog_api_client::datadogV2::model::TelemetryQuotaType;

#[tokio::main]
async fn main() {
    let body = TelemetryQuotaCreateRequest::new(TelemetryQuotaCreateData::new(
        TelemetryQuotaCreateAttributes::new(
            TelemetryQuotaGranularity::MONTHLY,
            1000000000000,
            "Example-Governance-Console".to_string(),
            TelemetryQuotaOrigin::SPANS,
        )
        .enabled(false)
        .notification_thresholds(vec![TelemetryQuotaNotificationThreshold::new(
            vec!["@test@example.com".to_string()],
            90,
        )]),
        TelemetryQuotaType::TELEMETRY_QUOTA,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_telemetry_quota", true);
    let api = GovernanceConsoleAPI::with_config(configuration);
    let resp = api.create_telemetry_quota(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
