// Update an access scope returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;
use datadog_api_client::datadogV2::model::FleetAccessScopeFeatures;
use datadog_api_client::datadogV2::model::FleetAccessScopeType;
use datadog_api_client::datadogV2::model::FleetAccessScopeUpdateAttributes;
use datadog_api_client::datadogV2::model::FleetAccessScopeUpdateData;
use datadog_api_client::datadogV2::model::FleetAccessScopeUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "fleet_access_scope" in the system
    let fleet_access_scope_id =
        uuid::Uuid::parse_str(&std::env::var("FLEET_ACCESS_SCOPE_ID").unwrap())
            .expect("Invalid UUID");
    let body = FleetAccessScopeUpdateRequest::new(FleetAccessScopeUpdateData::new(
        FleetAccessScopeUpdateAttributes::new()
            .features(FleetAccessScopeFeatures::new().configure(true)),
        FleetAccessScopeType::ACCESS_SCOPE,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_fleet_access_scope_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api
        .update_fleet_access_scope_v2(fleet_access_scope_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
