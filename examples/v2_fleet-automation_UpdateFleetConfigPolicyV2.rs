// Replace a configuration policy returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2ResourceType;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2Status;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2UpdateAttributes;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2UpdateData;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2UpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "fleet_config_policy" in the system
    let fleet_config_policy_id = std::env::var("FLEET_CONFIG_POLICY_ID").unwrap();
    let body =
        FleetConfigPolicyV2UpdateRequest::new(
            FleetConfigPolicyV2UpdateData::new(
                FleetConfigPolicyV2UpdateAttributes::new(
                    r#"[{"file_op":"merge-patch","file_path":"/datadog.yaml","patch":{"tags":["env:prod","updated:true"]}}]"#.to_string(),
                    "Updated Example-Fleet-Automation policy".to_string(),
                )
                    .description("Updated configuration policy".to_string())
                    .query("env:prod AND service:example-fleet-automation".to_string())
                    .status(FleetConfigPolicyV2Status::INACTIVE)
                    .tags(Some(vec!["team:fleet".to_string(), "updated:true".to_string()]))
                    .version(1),
                FleetConfigPolicyV2ResourceType::CONFIG_POLICY,
            ).id(fleet_config_policy_id.clone()),
        );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_fleet_config_policy_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api
        .update_fleet_config_policy_v2(fleet_config_policy_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
