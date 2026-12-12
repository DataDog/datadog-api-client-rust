// Update a situational knowledge entry returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeType;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "situational_knowledge" in the system
    let situational_knowledge_data_id = std::env::var("SITUATIONAL_KNOWLEDGE_DATA_ID").unwrap();
    let body =
        SecurityAgentSituationalKnowledgeUpdateRequest::new(
            SecurityAgentSituationalKnowledgeUpdateData::new(
                SecurityAgentSituationalKnowledgeUpdateAttributes::new(
                    "Large S3 reads from role backup-runner between 01:00 and 04:00 UTC are expected. Example-Bits-Security-Analyst".to_string(),
                    SecurityAgentSituationalKnowledgeStatus::DISABLED,
                )
                    .tags(vec!["service:backup".to_string()])
                    .title("Example-Bits-Security-Analyst".to_string()),
                situational_knowledge_data_id.clone(),
                SecurityAgentSituationalKnowledgeType::SITUATIONAL_KNOWLEDGE,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_situational_knowledge", true);
    configuration
        .set_unstable_operation_enabled("v2.update_security_agent_situational_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_situational_knowledge(situational_knowledge_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
