// Create a skill returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSkillCreateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSkillCreateData;
use datadog_api_client::datadogV2::model::SecurityAgentSkillCreateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentSkillStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSkillType;

#[tokio::main]
async fn main() {
    let body = SecurityAgentSkillCreateRequest::new(SecurityAgentSkillCreateData::new(
        SecurityAgentSkillCreateAttributes::new(
            r#"1. Check the user's recent VPN logins.
2. Ask the user to confirm the login. Example-Bits-Security-Analyst"#
                .to_string(),
            "Example-Bits-Security-Analyst".to_string(),
            SecurityAgentSkillStatus::DISABLED,
        )
        .tags(vec!["source:okta".to_string()]),
        SecurityAgentSkillType::SKILLS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_security_agent_skill", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.create_security_agent_skill(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
