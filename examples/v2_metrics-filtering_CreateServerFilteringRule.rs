// Create a Server filtering rule returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;
use datadog_api_client::datadogV2::model::MetricServerFilteringEntryInput;
use datadog_api_client::datadogV2::model::MetricServerFilteringEntryType;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleCreateAttributes;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleCreateData;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleCreateRequest;
use datadog_api_client::datadogV2::model::MetricServerFilteringRuleType;

#[tokio::main]
async fn main() {
    let body =
        MetricServerFilteringRuleCreateRequest::new(MetricServerFilteringRuleCreateData::new(
            MetricServerFilteringRuleCreateAttributes::new(
                vec![MetricServerFilteringEntryInput::new(
                    MetricServerFilteringEntryType::METRIC_SERVER_FILTERING_PREFIXES,
                    "myapp.".to_string(),
                )],
                "my-rule".to_string(),
            ),
            MetricServerFilteringRuleType::METRIC_SERVER_FILTERING_RULES,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_server_filtering_rule", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api.create_server_filtering_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
