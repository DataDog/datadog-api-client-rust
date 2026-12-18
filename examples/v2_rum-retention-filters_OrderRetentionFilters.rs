// Order RUM retention filters returns "Ordered" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum_retention_filters::RUMRetentionFiltersAPI;
use datadog_api_client::datadogV2::model::RUMRetentionFilterType;
use datadog_api_client::datadogV2::model::RUMRetentionFiltersOrderData;
use datadog_api_client::datadogV2::model::RUMRetentionFiltersOrderRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // there is a valid "rum_retention_filter" in the system
    let rum_retention_filter_data_id = std::env::var("RUM_RETENTION_FILTER_DATA_ID").unwrap();
    let body = RUMRetentionFiltersOrderRequest::new().data(vec![
        RUMRetentionFiltersOrderData::new(
            "default_sessions".to_string(),
            RUMRetentionFilterType::RETENTION_FILTERS,
        ),
        RUMRetentionFiltersOrderData::new(
            rum_retention_filter_data_id.clone(),
            RUMRetentionFilterType::RETENTION_FILTERS,
        ),
        RUMRetentionFiltersOrderData::new(
            "default_errors".to_string(),
            RUMRetentionFilterType::RETENTION_FILTERS,
        ),
    ]);
    let configuration = datadog::Configuration::new();
    let api = RUMRetentionFiltersAPI::with_config(configuration);
    let resp = api
        .order_retention_filters(
            Uuid::parse_str("15941ba1-e256-4701-9443-96c824b13e88").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
