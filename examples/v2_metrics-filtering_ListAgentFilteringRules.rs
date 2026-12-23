// List Agent filtering rules returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::ListAgentFilteringRulesOptionalParams;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_agent_filtering_rules", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api
        .list_agent_filtering_rules(ListAgentFilteringRulesOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
