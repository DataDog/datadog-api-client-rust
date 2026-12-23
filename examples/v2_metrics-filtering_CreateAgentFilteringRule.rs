// Create an Agent filtering rule returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;
use datadog_api_client::datadogV2::model::MetricAgentFilteringEntryInput;
use datadog_api_client::datadogV2::model::MetricAgentFilteringEntryType;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleCreateAttributes;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleCreateData;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleCreateRequest;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleType;

#[tokio::main]
async fn main() {
    let body = MetricAgentFilteringRuleCreateRequest::new(MetricAgentFilteringRuleCreateData::new(
        MetricAgentFilteringRuleCreateAttributes::new(
            vec![MetricAgentFilteringEntryInput::new(
                MetricAgentFilteringEntryType::METRIC_AGENT_FILTERING_PREFIXES,
                "myapp.".to_string(),
            )],
            "my-rule".to_string(),
        ),
        MetricAgentFilteringRuleType::METRIC_AGENT_FILTERING_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_agent_filtering_rule", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api.create_agent_filtering_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
