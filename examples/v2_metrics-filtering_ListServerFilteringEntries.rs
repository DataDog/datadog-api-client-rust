// List Server filtering entries returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::ListServerFilteringEntriesOptionalParams;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_server_filtering_entries", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api
        .list_server_filtering_entries(ListServerFilteringEntriesOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
