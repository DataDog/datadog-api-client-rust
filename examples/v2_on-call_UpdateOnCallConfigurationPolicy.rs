// Update an On-Call configuration policy returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_on_call::OnCallAPI;
use datadog_api_client::datadogV2::api_on_call::UpdateOnCallConfigurationPolicyOptionalParams;
use datadog_api_client::datadogV2::model::ConfigurationPolicyChannel;
use datadog_api_client::datadogV2::model::ConfigurationPolicyPolicyType;
use datadog_api_client::datadogV2::model::ConfigurationPolicyRequestAttributes;
use datadog_api_client::datadogV2::model::ConfigurationPolicyRequestRelationships;
use datadog_api_client::datadogV2::model::ConfigurationPolicyScope;
use datadog_api_client::datadogV2::model::ConfigurationPolicyType;
use datadog_api_client::datadogV2::model::ConfigurationPolicyUpdateRequest;
use datadog_api_client::datadogV2::model::ConfigurationPolicyUpdateRequestData;
use datadog_api_client::datadogV2::model::ConfigurationPolicyUrgency;
use datadog_api_client::datadogV2::model::DataRelationshipsTeams;
use datadog_api_client::datadogV2::model::DataRelationshipsTeamsDataItems;
use datadog_api_client::datadogV2::model::DataRelationshipsTeamsDataItemsType;

#[tokio::main]
async fn main() {
    let body = ConfigurationPolicyUpdateRequest::new(
        ConfigurationPolicyUpdateRequestData::new(
            ConfigurationPolicyRequestAttributes::new(
                true,
                true,
                ConfigurationPolicyPolicyType::NOTIFICATION_PROFILE,
                ConfigurationPolicyScope::new(
                    ConfigurationPolicyChannel::PUSH,
                    5,
                    ConfigurationPolicyUrgency::HIGH,
                ),
            ),
            ConfigurationPolicyType::CONFIGURATION_POLICIES,
        )
        .id("3f2c9c3e-5f5b-4c8f-9a5e-2f0e7b0d1a11".to_string())
        .relationships(ConfigurationPolicyRequestRelationships::new().teams(
            DataRelationshipsTeams::new().data(vec![DataRelationshipsTeamsDataItems::new(
                "00000000-da3a-0000-0000-000000000000".to_string(),
                DataRelationshipsTeamsDataItemsType::TEAMS,
            )]),
        )),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_on_call_configuration_policy", true);
    let api = OnCallAPI::with_config(configuration);
    let resp = api
        .update_on_call_configuration_policy(
            "3f2c9c3e-5f5b-4c8f-9a5e-2f0e7b0d1a11".to_string(),
            body,
            UpdateOnCallConfigurationPolicyOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
