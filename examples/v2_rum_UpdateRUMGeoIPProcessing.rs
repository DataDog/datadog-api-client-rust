// Update GeoIP processing configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum::RUMAPI;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingType;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateAttributes;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateData;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "rum_application" in the system
    let rum_application_data_id =
        uuid::Uuid::parse_str(&std::env::var("RUM_APPLICATION_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body = RUMGeoIPProcessingUpdateRequest::new(RUMGeoIPProcessingUpdateData::new(
        RUMGeoIPProcessingUpdateAttributes::new()
            .remove_geo(false)
            .remove_ip(true),
        rum_application_data_id.clone(),
        RUMGeoIPProcessingType::RUM_GEOIP_PROCESSING,
    ));
    let configuration = datadog::Configuration::new();
    let api = RUMAPI::with_config(configuration);
    let resp = api
        .update_rum_geo_ip_processing(rum_application_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
