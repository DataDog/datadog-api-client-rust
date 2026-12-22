// Delete a user-defined signal grouping strategy returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;

#[tokio::main]
async fn main() {
    // there is a valid "signal_grouping_strategy" in the system
    let signal_grouping_strategy_data_attributes_version: i64 =
        std::env::var("SIGNAL_GROUPING_STRATEGY_DATA_ATTRIBUTES_VERSION")
            .unwrap()
            .parse()
            .unwrap();
    let signal_grouping_strategy_data_id =
        std::env::var("SIGNAL_GROUPING_STRATEGY_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_signal_grouping_strategy", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .delete_signal_grouping_strategy(
            signal_grouping_strategy_data_id.clone(),
            signal_grouping_strategy_data_attributes_version.clone(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
