// Validate a notification rule change returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_on_call::OnCallAPI;
use datadog_api_client::datadogV2::api_on_call::ValidateOnCallConfigurationPoliciesOptionalParams;
use datadog_api_client::datadogV2::model::ConfigurationPolicyPolicyType;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationChannelType;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationNotificationRule;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationRequest;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationRequestAttributes;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationRequestData;
use datadog_api_client::datadogV2::model::ConfigurationPolicyValidationType;
use datadog_api_client::datadogV2::model::OnCallNotificationRuleCategory;

#[tokio::main]
async fn main() {
    let body =
        ConfigurationPolicyValidationRequest::new(ConfigurationPolicyValidationRequestData::new(
            ConfigurationPolicyValidationRequestAttributes::new(
                ConfigurationPolicyPolicyType::NOTIFICATION_PROFILE,
            )
            .notification_rule(ConfigurationPolicyValidationNotificationRule::new(
                OnCallNotificationRuleCategory::HIGH_URGENCY,
                ConfigurationPolicyValidationChannelType::EMAIL,
                15,
            ))
            .notification_rule_id("1562fab3-a8c2-49e2-8f3a-28dcda2405e2".to_string()),
            ConfigurationPolicyValidationType::CONFIGURATION_POLICY_VALIDATIONS,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.validate_on_call_configuration_policies", true);
    let api = OnCallAPI::with_config(configuration);
    let resp = api
        .validate_on_call_configuration_policies(
            body,
            ValidateOnCallConfigurationPoliciesOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
