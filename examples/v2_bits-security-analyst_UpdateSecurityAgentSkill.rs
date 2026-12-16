// Update a skill returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSkillStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSkillType;
use datadog_api_client::datadogV2::model::SecurityAgentSkillUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSkillUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentSkillUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "skill" in the system
    let skill_data_attributes_name = std::env::var("SKILL_DATA_ATTRIBUTES_NAME").unwrap();
    let skill_data_id = std::env::var("SKILL_DATA_ID").unwrap();
    let body = SecurityAgentSkillUpdateRequest::new(SecurityAgentSkillUpdateData::new(
        SecurityAgentSkillUpdateAttributes::new(
            r#"1. Check the user's recent VPN logins.
2. Check the device posture.
3. Ask the user to confirm the login. Example-Bits-Security-Analyst"#
                .to_string(),
            skill_data_attributes_name.clone(),
            SecurityAgentSkillStatus::DISABLED,
        )
        .tags(vec!["source:okta".to_string()]),
        skill_data_id.clone(),
        SecurityAgentSkillType::SKILLS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_security_agent_skill", true);
    configuration.set_unstable_operation_enabled("v2.update_security_agent_skill", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_skill(skill_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
