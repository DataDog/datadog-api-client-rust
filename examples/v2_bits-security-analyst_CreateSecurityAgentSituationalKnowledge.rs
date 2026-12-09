// Create situational knowledge returns "Created" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateData;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateRequest;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeCreateStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeType;

#[tokio::main]
async fn main() {
    let body = SecurityAgentSituationalKnowledgeCreateRequest::new(
        SecurityAgentSituationalKnowledgeCreateData::new(
            SecurityAgentSituationalKnowledgeCreateAttributes::new(
                "Security team is running an authorized scan from 203.0.113.10 through Friday."
                    .to_string(),
            )
            .applicable_datasource(Some("aws_cloudtrail".to_string()))
            .expires_at(Some(
                DateTime::parse_from_rfc3339("2026-12-31T23:59:59+00:00")
                    .expect("Failed to parse datetime")
                    .with_timezone(&Utc),
            ))
            .status(SecurityAgentSituationalKnowledgeCreateStatus::ENABLED)
            .tags(vec!["source:cloudtrail".to_string()])
            .title("Planned penetration test".to_string()),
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
