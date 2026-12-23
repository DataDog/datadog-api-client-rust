// Create a tag aggregation rule returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics::MetricsAPI;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleCreateAttributes;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleCreateData;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleCreateRequest;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleType;

#[tokio::main]
async fn main() {
    let body = MetricTagAggregationRuleCreateRequest::new(MetricTagAggregationRuleCreateData::new(
        MetricTagAggregationRuleCreateAttributes::new(
            vec!["my.metric".to_string()],
            "my-rule".to_string(),
        ),
        MetricTagAggregationRuleType::METRIC_TAG_AGGREGATION_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_tag_aggregation_rule", true);
    let api = MetricsAPI::with_config(configuration);
    let resp = api.create_tag_aggregation_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
