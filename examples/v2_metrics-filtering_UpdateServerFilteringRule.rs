// Update a Server filtering rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;
use datadog_api_client::datadogV2::model::MetricServerFilteringEntryInput;
use datadog_api_client::datadogV2::model::MetricServerFilteringEntryType;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleType;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleUpdateData;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleUpdateRequest;

#[tokio::main]
async fn main() {
    let body =
        MetricServerFilteringRuleUpdateRequest::new(MetricServerFilteringRuleUpdateData::new(
            MetricServerFilteringRuleUpdateAttributes::new()
                .entries_to_add(vec![MetricServerFilteringEntryInput::new(
                    MetricServerFilteringEntryType::METRIC_SERVER_FILTERING_PREFIXES,
                    "myapp.".to_string(),
                )])
                .entries_to_remove(vec![MetricServerFilteringEntryInput::new(
                    MetricServerFilteringEntryType::METRIC_SERVER_FILTERING_PREFIXES,
                    "myapp.".to_string(),
                )])
                .name("my-rule".to_string()),
            "550e8400-e29b-41d4-a716-446655440000".to_string(),
            MetricServerFilteringRuleType::METRIC_SERVER_FILTERING_RULES,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_server_filtering_rule", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api
        .update_server_filtering_rule("id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
