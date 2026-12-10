// Update the global knowledge returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentGlobalKnowledgeType;
use datadog_api_client::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateRequest;

#[tokio::main]
async fn main() {
    let body =
        SecurityAgentGlobalKnowledgeUpdateRequest::new(
            SecurityAgentGlobalKnowledgeUpdateData::new(
                SecurityAgentGlobalKnowledgeUpdateAttributes::new(
                    "Production runs in AWS us-east-1. The security team is on call in the sec-oncall Slack channel.".to_string(),
                ),
                SecurityAgentGlobalKnowledgeType::BITS_AI_ANALYST_GLOBAL_KNOWLEDGE,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_agent_global_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.update_security_agent_global_knowledge(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
