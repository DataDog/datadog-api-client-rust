// Update situational knowledge returns "OK" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeType;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateRequest;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentSituationalKnowledgeUpdateRequest::new(
            SecurityAgentSituationalKnowledgeUpdateData::new(
                SecurityAgentSituationalKnowledgeUpdateAttributes::new()
                    .applicable_datasource(Some("aws_cloudtrail".to_string()))
                    .content(
                        "Security team is running an authorized scan from 203.0.113.10 through next Monday.".to_string(),
                    )
                    .expected_version(1)
                    .expires_at(
                        Some(
                            DateTime::parse_from_rfc3339("2026-12-31T23:59:59+00:00")
                                .expect("Failed to parse datetime")
                                .with_timezone(&Utc),
                        ),
                    )
                    .status(SecurityAgentSituationalKnowledgeStatus::ENABLED)
                    .tags(vec!["source:cloudtrail".to_string()])
                    .title("Planned penetration test".to_string()),
                SecurityAgentSituationalKnowledgeType::SITUATIONAL_KNOWLEDGE,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_security_agent_situational_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_situational_knowledge("knowledge_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
