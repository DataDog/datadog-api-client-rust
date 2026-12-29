// Patch an entity returns "ACCEPTED" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_software_catalog::SoftwareCatalogAPI;
use datadog_api_client::datadogV2::model::UpdateCatalogEntityRequest;
use datadog_api_client::datadogV2::model::UpdateCatalogEntityRequestMetadata;

#[tokio::main]
async fn main() {
    // there is a valid "entity" in the system
    let entity_data_0_attributes_name = std::env::var("ENTITY_DATA_0_ATTRIBUTES_NAME").unwrap();
    let body = UpdateCatalogEntityRequest::new(
        "v3".to_string(),
        "service".to_string(),
        UpdateCatalogEntityRequestMetadata::new(entity_data_0_attributes_name.clone()),
    );
    let configuration = datadog::Configuration::new();
    let api = SoftwareCatalogAPI::with_config(configuration);
    let resp = api.update_catalog_entity(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
