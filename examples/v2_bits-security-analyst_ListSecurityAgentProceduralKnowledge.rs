// List procedural knowledge returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::api_bits_security_analyst::ListSecurityAgentProceduralKnowledgeOptionalParams;
use datadog_api_client::datadogV2::model::SecurityAgentProceduralKnowledgeStatus;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_procedural_knowledge", true);
    configuration
        .set_unstable_operation_enabled("v2.list_security_agent_procedural_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .list_security_agent_procedural_knowledge(
            ListSecurityAgentProceduralKnowledgeOptionalParams::default()
                .filter_status(SecurityAgentProceduralKnowledgeStatus::DISABLED)
                .page_size(50),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
