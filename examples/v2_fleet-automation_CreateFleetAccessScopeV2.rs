// Create an access scope returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;
use datadog_api_client::datadogV2::model::FleetAccessScopeCreateAttributes;
use datadog_api_client::datadogV2::model::FleetAccessScopeCreateData;
use datadog_api_client::datadogV2::model::FleetAccessScopeCreateRequest;
use datadog_api_client::datadogV2::model::FleetAccessScopeFeatures;
use datadog_api_client::datadogV2::model::FleetAccessScopeType;

#[tokio::main]
async fn main() {
    let body = FleetAccessScopeCreateRequest::new(FleetAccessScopeCreateData::new(
        FleetAccessScopeCreateAttributes::new(
            "Test Example-Fleet-Automation scope".to_string(),
            FleetAccessScopeFeatures::new()
                .configure(false)
                .upgrade(true),
        )
        .query("env:prod AND service:example-fleet-automation".to_string()),
        FleetAccessScopeType::ACCESS_SCOPE,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_fleet_access_scope_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api.create_fleet_access_scope_v2(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
