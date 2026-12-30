// Update a Bits Security Analyst detection rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentDetectionRuleType;
use datadog_api_client::datadogV2::model::SecurityAgentDetectionRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentDetectionRuleUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentDetectionRuleUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "security_rule" in the system
    let security_rule_id = std::env::var("SECURITY_RULE_ID").unwrap();
    let body =
        SecurityAgentDetectionRuleUpdateRequest::new(SecurityAgentDetectionRuleUpdateData::new(
            SecurityAgentDetectionRuleUpdateAttributes::new(false),
            security_rule_id.clone(),
            SecurityAgentDetectionRuleType::SECURITY_AGENT_DETECTION_RULE,
        ));
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_detection_rule(security_rule_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
