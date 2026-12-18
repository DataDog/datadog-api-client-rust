// Update GeoIP processing configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum::RUMAPI;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingType;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateAttributes;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateData;
use datadog_api_client::datadogV2::model::RUMGeoIPProcessingUpdateRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = RUMGeoIPProcessingUpdateRequest::new(RUMGeoIPProcessingUpdateData::new(
        RUMGeoIPProcessingUpdateAttributes::new()
            .remove_geo(false)
            .remove_ip(true),
        Uuid::parse_str("15941ba1-e256-4701-9443-96c824b13e88").expect("invalid UUID"),
        RUMGeoIPProcessingType::RUM_GEOIP_PROCESSING,
    ));
    let configuration = datadog::Configuration::new();
    let api = RUMAPI::with_config(configuration);
    let resp = api
        .update_rum_geo_ip_processing(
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
