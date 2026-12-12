// Create a procedural knowledge entry returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeCreateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeCreateData;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeCreateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeType;

#[tokio::main]
async fn main() {
    let body = SecurityAgentProceduralKnowledgeCreateRequest::new(
        SecurityAgentProceduralKnowledgeCreateData::new(
            SecurityAgentProceduralKnowledgeCreateAttributes::new(
                r#"1. Check the user's recent VPN logins.
2. Ask the user to confirm the login. Example-Bits-Security-Analyst"#
                    .to_string(),
                "Example-Bits-Security-Analyst".to_string(),
                SecurityAgentProceduralKnowledgeStatus::DISABLED,
            )
            .tags(vec!["source:okta".to_string()]),
            SecurityAgentProceduralKnowledgeType::PROCEDURAL_KNOWLEDGE,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_procedural_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.create_security_agent_procedural_knowledge(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
