// Set a detection rule activation returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationType;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentRuleActivationUpdateRequest;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentRuleActivationUpdateRequest::new(SecurityAgentRuleActivationUpdateData::new(
            SecurityAgentRuleActivationUpdateAttributes::new().enabled(true),
            SecurityAgentRuleActivationType::RULE_ACTIVATION,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_agent_rule_activation", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_rule_activation("abc-def-ghi".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
