// Delete a configuration policy returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;

#[tokio::main]
async fn main() {
    // there is a valid "fleet_config_policy" in the system
    let fleet_config_policy_id = std::env::var("FLEET_CONFIG_POLICY_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_fleet_config_policy_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api
        .delete_fleet_config_policy_v2(fleet_config_policy_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
