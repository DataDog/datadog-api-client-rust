// Create a situational knowledge entry returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateData;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeType;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentSituationalKnowledgeCreateRequest::new(
            SecurityAgentSituationalKnowledgeCreateData::new(
                SecurityAgentSituationalKnowledgeCreateAttributes::new(
                    "Large S3 reads from role backup-runner between 01:00 and 03:00 UTC are expected. Example-Bits-Security-Analyst".to_string(),
                    SecurityAgentSituationalKnowledgeStatus::DISABLED,
                )
                    .tags(vec!["service:backup".to_string()])
                    .title("Example-Bits-Security-Analyst".to_string()),
                SecurityAgentSituationalKnowledgeType::SITUATIONAL_KNOWLEDGE,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_situational_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.create_security_agent_situational_knowledge(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
