// Get data observability monitor run status returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_data_observability::DataObservabilityAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.get_data_observability_monitor_run_status", true);
    let api = DataObservabilityAPI::with_config(configuration);
    let resp = api
        .get_data_observability_monitor_run_status("run_id".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
