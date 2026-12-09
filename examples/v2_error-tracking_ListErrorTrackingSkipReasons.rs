// List Error Tracking skip reasons returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_error_tracking::ErrorTrackingAPI;
use datadog_api_client::datadogV2::api_error_tracking::ListErrorTrackingSkipReasonsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_error_tracking_skip_reasons", true);
    let api = ErrorTrackingAPI::with_config(configuration);
    let resp = api
        .list_error_tracking_skip_reasons(ListErrorTrackingSkipReasonsOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
