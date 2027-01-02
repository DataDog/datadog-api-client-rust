// Start a logs patterns query returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_logs::LogsAPI;
use datadog_api_client::datadogV2::model::LogsPatternsQueryOptions;
use datadog_api_client::datadogV2::model::LogsPatternsQueryRequest;
use datadog_api_client::datadogV2::model::LogsPatternsQueryRequestAttributes;
use datadog_api_client::datadogV2::model::LogsPatternsQueryRequestData;
use datadog_api_client::datadogV2::model::LogsPatternsQueryType;
use datadog_api_client::datadogV2::model::LogsQueryFilter;
use datadog_api_client::datadogV2::model::LogsStorageTier;

#[tokio::main]
async fn main() {
    let body = LogsPatternsQueryRequest::new(LogsPatternsQueryRequestData::new(
        LogsPatternsQueryRequestAttributes::new()
            .filter(
                LogsQueryFilter::new()
                    .from("now-15m".to_string())
                    .indexes(vec!["main".to_string(), "web".to_string()])
                    .query("service:web-api AND @http.status_code:[200 TO 299]".to_string())
                    .storage_tier(LogsStorageTier::INDEXES)
                    .to("now".to_string()),
            )
            .group_by(vec!["service".to_string(), "status".to_string()])
            .options(
                LogsPatternsQueryOptions::new()
                    .ignore_empty_values(true)
                    .sample_size(10000)
                    .samples_per_pattern(5)
                    .scaled(true)
                    .time_buckets(10)
                    .timezone("UTC".to_string()),
            )
            .pattern_field("message".to_string()),
        LogsPatternsQueryType::LOGS_PATTERNS_QUERY,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_logs_patterns_query", true);
    let api = LogsAPI::with_config(configuration);
    let resp = api.create_logs_patterns_query(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
