// Get the Error Tracking ingestion summary returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_error_tracking::ErrorTrackingAPI;
use datadog_api_client::datadogV2::api_error_tracking::GetErrorTrackingIngestionSummaryOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_error_tracking_ingestion_summary", true);
    let api = ErrorTrackingAPI::with_config(configuration);
    let resp = api
        .get_error_tracking_ingestion_summary(
            1636625471000,
            1636629071000,
            GetErrorTrackingIngestionSummaryOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
