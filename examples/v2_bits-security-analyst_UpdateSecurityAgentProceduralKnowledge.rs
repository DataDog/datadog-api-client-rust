// Update a procedural knowledge entry returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeType;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "procedural_knowledge" in the system
    let procedural_knowledge_data_attributes_name =
        std::env::var("PROCEDURAL_KNOWLEDGE_DATA_ATTRIBUTES_NAME").unwrap();
    let procedural_knowledge_data_id = std::env::var("PROCEDURAL_KNOWLEDGE_DATA_ID").unwrap();
    let body = SecurityAgentProceduralKnowledgeUpdateRequest::new(
        SecurityAgentProceduralKnowledgeUpdateData::new(
            SecurityAgentProceduralKnowledgeUpdateAttributes::new(
                r#"1. Check the user's recent VPN logins.
2. Check the device posture.
3. Ask the user to confirm the login. Example-Bits-Security-Analyst"#
                    .to_string(),
                procedural_knowledge_data_attributes_name.clone(),
                SecurityAgentProceduralKnowledgeStatus::DISABLED,
            )
            .tags(vec!["source:okta".to_string()]),
            procedural_knowledge_data_id.clone(),
            SecurityAgentProceduralKnowledgeType::PROCEDURAL_KNOWLEDGE,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_procedural_knowledge", true);
    configuration
        .set_unstable_operation_enabled("v2.update_security_agent_procedural_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_procedural_knowledge(procedural_knowledge_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
