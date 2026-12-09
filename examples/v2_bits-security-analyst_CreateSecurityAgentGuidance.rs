// Create guidance returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceCreateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceCreateData;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceCreateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceStatus;
use datadog_api_client::datadogV2::model::SecurityAgentGuidanceType;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentGuidanceCreateRequest::new(
            SecurityAgentGuidanceCreateData::new(
                SecurityAgentGuidanceCreateAttributes::new(
                    "1. Check whether the user has an approved travel ticket. 2. Verify MFA method and device posture.".to_string(),
                    "Okta impossible travel triage".to_string(),
                )
                    .status(SecurityAgentGuidanceStatus::ENABLED)
                    .tags(vec!["source:okta".to_string()]),
                SecurityAgentGuidanceType::GUIDANCE,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_security_agent_guidance", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.create_security_agent_guidance(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
