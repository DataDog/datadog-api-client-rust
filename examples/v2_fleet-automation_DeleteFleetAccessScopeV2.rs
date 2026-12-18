// Delete an access scope returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;

#[tokio::main]
async fn main() {
    // there is a valid "fleet_access_scope" in the system
    let fleet_access_scope_id =
        uuid::Uuid::parse_str(&std::env::var("FLEET_ACCESS_SCOPE_ID").unwrap())
            .expect("Invalid UUID");
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_fleet_access_scope_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api
        .delete_fleet_access_scope_v2(fleet_access_scope_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
