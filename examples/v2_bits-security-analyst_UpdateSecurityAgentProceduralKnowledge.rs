// Update a procedural knowledge entry returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeRequest;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeRequestData;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeType;

#[tokio::main]
async fn main() {
    let body = SecurityAgentProceduralKnowledgeRequest::new(
        SecurityAgentProceduralKnowledgeRequestData::new(
            SecurityAgentProceduralKnowledgeRequestAttributes::new(
                r#"1. Check the user's recent VPN logins.
2. Ask the user to confirm the login."#
                    .to_string(),
                "Triage impossible travel".to_string(),
            )
            .status(SecurityAgentProceduralKnowledgeStatus::ENABLED)
            .tags(vec!["source:okta".to_string()]),
            SecurityAgentProceduralKnowledgeType::BITS_AI_ANALYST_PROCEDURAL_KNOWLEDGE,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_security_agent_procedural_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_procedural_knowledge("knowledge_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
