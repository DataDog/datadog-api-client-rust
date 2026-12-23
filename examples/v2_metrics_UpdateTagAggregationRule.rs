// Update a tag aggregation rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics::MetricsAPI;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleType;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleUpdateData;
use datadog_api_client::datadogV2::model::MetricTagAggregationRuleUpdateRequest;

#[tokio::main]
async fn main() {
    let body = MetricTagAggregationRuleUpdateRequest::new(MetricTagAggregationRuleUpdateData::new(
        MetricTagAggregationRuleUpdateAttributes::new()
            .metrics_to_add(vec!["my.metric".to_string()])
            .metrics_to_remove(vec!["my.other.metric".to_string()])
            .rule_name("my-rule".to_string()),
        "abc".to_string(),
        MetricTagAggregationRuleType::METRIC_TAG_AGGREGATION_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_tag_aggregation_rule", true);
    let api = MetricsAPI::with_config(configuration);
    let resp = api
        .update_tag_aggregation_rule("id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
