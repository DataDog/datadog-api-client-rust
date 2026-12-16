// Create a configuration policy returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_fleet_automation::FleetAutomationAPI;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2CreateAttributes;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2CreateData;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2CreateRequest;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2ResourceType;
use datadog_api_client::datadogV2::model::FleetConfigPolicyV2Status;

#[tokio::main]
async fn main() {
    let body =
        FleetConfigPolicyV2CreateRequest::new(
            FleetConfigPolicyV2CreateData::new(
                FleetConfigPolicyV2CreateAttributes::new(
                    r#"[{"file_op":"merge-patch","file_path":"/datadog.yaml","patch":{"tags":["env:prod"]}}]"#.to_string(),
                    "Test Example-Fleet-Automation policy".to_string(),
                )
                    .description("Configuration policy created by BDD test".to_string())
                    .query("env:prod AND service:example-fleet-automation".to_string())
                    .status(FleetConfigPolicyV2Status::INACTIVE)
                    .tags(Some(vec!["team:fleet".to_string()])),
                FleetConfigPolicyV2ResourceType::CONFIG_POLICY,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_fleet_config_policy_v2", true);
    let api = FleetAutomationAPI::with_config(configuration);
    let resp = api.create_fleet_config_policy_v2(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
