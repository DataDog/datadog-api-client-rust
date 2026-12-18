// Update a RUM retention filter returns "Updated" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum_retention_filters::RUMRetentionFiltersAPI;
use datadog_api_client::datadogV2::model::RUMRetentionFilterEventType;
use datadog_api_client::datadogV2::model::RUMRetentionFilterType;
use datadog_api_client::datadogV2::model::RUMRetentionFilterUpdateAttributes;
use datadog_api_client::datadogV2::model::RUMRetentionFilterUpdateData;
use datadog_api_client::datadogV2::model::RUMRetentionFilterUpdateRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // there is a valid "rum_retention_filter" in the system
    let rum_retention_filter_data_id = std::env::var("RUM_RETENTION_FILTER_DATA_ID").unwrap();
    let body = RUMRetentionFilterUpdateRequest::new(RUMRetentionFilterUpdateData::new(
        RUMRetentionFilterUpdateAttributes::new()
            .enabled(true)
            .event_type(RUMRetentionFilterEventType::VIEW)
            .name("Test updating retention filter".to_string())
            .query("view_query".to_string())
            .sample_rate(100.0 as f64),
        rum_retention_filter_data_id.clone(),
        RUMRetentionFilterType::RETENTION_FILTERS,
    ));
    let configuration = datadog::Configuration::new();
    let api = RUMRetentionFiltersAPI::with_config(configuration);
    let resp = api
        .update_retention_filter(
            Uuid::parse_str("15941ba1-e256-4701-9443-96c824b13e88").expect("invalid UUID"),
            rum_retention_filter_data_id.clone(),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
