// Run a data observability monitor returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_data_observability::DataObservabilityAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.run_data_observability_monitor", true);
    let api = DataObservabilityAPI::with_config(configuration);
    let resp = api
        .run_data_observability_monitor(9223372036854775807)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
