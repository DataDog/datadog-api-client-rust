// Update an Agent filtering rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_metrics_filtering::MetricsFilteringAPI;
use datadog_api_client::datadogV2::model::MetricAgentFilteringEntryInput;
use datadog_api_client::datadogV2::model::MetricAgentFilteringEntryType;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleType;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleUpdateData;
use datadog_api_client::datadogV2::model::MetricAgentFilteringRuleUpdateRequest;

#[tokio::main]
async fn main() {
    let body = MetricAgentFilteringRuleUpdateRequest::new(MetricAgentFilteringRuleUpdateData::new(
        MetricAgentFilteringRuleUpdateAttributes::new()
            .entries_to_add(vec![MetricAgentFilteringEntryInput::new(
                MetricAgentFilteringEntryType::METRIC_AGENT_FILTERING_PREFIXES,
                "myapp.".to_string(),
            )])
            .entries_to_remove(vec![MetricAgentFilteringEntryInput::new(
                MetricAgentFilteringEntryType::METRIC_AGENT_FILTERING_PREFIXES,
                "myapp.".to_string(),
            )])
            .name("my-rule".to_string()),
        "abc".to_string(),
        MetricAgentFilteringRuleType::METRIC_AGENT_FILTERING_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_agent_filtering_rule", true);
    let api = MetricsFilteringAPI::with_config(configuration);
    let resp = api
        .update_agent_filtering_rule("id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
