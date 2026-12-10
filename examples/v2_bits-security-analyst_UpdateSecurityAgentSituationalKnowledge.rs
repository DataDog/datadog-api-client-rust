// Update a situational knowledge entry returns "OK" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeNonDeletedStatus;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeRequest;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeRequestData;
use datadog_api_client::datadogV2::model::SecurityAgentSituationalKnowledgeType;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentSituationalKnowledgeRequest::new(
            SecurityAgentSituationalKnowledgeRequestData::new(
                SecurityAgentSituationalKnowledgeRequestAttributes::new(
                    "The backup-runner service account logs in from 10.0.0.0/8 every night at 02:00 UTC.".to_string(),
                    SecurityAgentSituationalKnowledgeNonDeletedStatus::ENABLED,
                )
                    .applicable_datasource("cloudtrail".to_string())
                    .approve(false)
                    .expected_version(2)
                    .expiration_time(
                        DateTime::parse_from_rfc3339("2027-01-01T00:00:00+00:00")
                            .expect("Failed to parse datetime")
                            .with_timezone(&Utc),
                    )
                    .knowledge_source_id("run-42".to_string())
                    .tags(vec!["service:backup-runner".to_string()])
                    .title("Nightly backup job".to_string()),
                SecurityAgentSituationalKnowledgeType::BITS_AI_ANALYST_SITUATIONAL_KNOWLEDGE,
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
