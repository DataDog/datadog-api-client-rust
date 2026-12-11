// Update a RUM exclusion filter returns "Updated" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum_retention_filters::RUMRetentionFiltersAPI;
use datadog_api_client::datadogV2::model::RUMExclusionFilterType;
use datadog_api_client::datadogV2::model::RUMExclusionFilterUpdateAttributes;
use datadog_api_client::datadogV2::model::RUMExclusionFilterUpdateData;
use datadog_api_client::datadogV2::model::RUMExclusionFilterUpdateRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    // there is a valid "rum_exclusion_filter" in the system
    let rum_exclusion_filter_data_id = std::env::var("RUM_EXCLUSION_FILTER_DATA_ID").unwrap();
    let body = RUMExclusionFilterUpdateRequest::new(RUMExclusionFilterUpdateData::new(
        RUMExclusionFilterUpdateAttributes::new()
            .enabled(false)
            .name("Example-RUM-Retention-Filter-updated".to_string()),
        rum_exclusion_filter_data_id.clone(),
        RUMExclusionFilterType::EXCLUSION_FILTERS,
    ));
    let configuration = datadog::Configuration::new();
    let api = RUMRetentionFiltersAPI::with_config(configuration);
    let resp = api
        .update_exclusion_filter(
            Uuid::parse_str("a33671aa-24fd-4dcd-ba4b-5bbdbafe7690").expect("invalid UUID"),
            rum_exclusion_filter_data_id.clone(),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
