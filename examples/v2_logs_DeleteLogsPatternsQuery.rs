// Cancel a logs patterns query returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_logs::LogsAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_logs_patterns_query", true);
    let api = LogsAPI::with_config(configuration);
    let resp = api
        .delete_logs_patterns_query("request_id".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
