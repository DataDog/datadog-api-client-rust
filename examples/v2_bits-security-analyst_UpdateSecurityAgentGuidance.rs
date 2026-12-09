// Update guidance returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceStatus;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceType;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceUpdateRequest;

#[tokio::main]
async fn main() {
    let body = SecurityAgentGuidanceUpdateRequest::new(SecurityAgentGuidanceUpdateData::new(
        SecurityAgentGuidanceUpdateAttributes::new()
            .content(
                "1. Check approved travel tickets. 2. Verify MFA method and device posture."
                    .to_string(),
            )
            .expected_version(1)
            .name("Okta impossible travel triage".to_string())
            .status(SecurityAgentGuidanceStatus::ENABLED)
            .tags(vec!["source:okta".to_string()]),
        SecurityAgentGuidanceType::GUIDANCE,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_agent_guidance", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_guidance("guidance_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
