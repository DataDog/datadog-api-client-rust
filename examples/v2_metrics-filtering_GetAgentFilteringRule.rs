// Get an Agent filtering rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::GetAgentFilteringRuleOptionalParams;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_agent_filtering_rule", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api
        .get_agent_filtering_rule(
            "id".to_string(),
            GetAgentFilteringRuleOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
