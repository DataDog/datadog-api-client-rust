// Get a tag aggregation rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics::GetTagAggregationRuleOptionalParams;
use datadog_api_client::datadogV2::api_metrics::MetricsAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_tag_aggregation_rule", true);
    let api = MetricsAPI::with_config(configuration);
    let resp = api
        .get_tag_aggregation_rule(
            "id".to_string(),
            GetTagAggregationRuleOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
