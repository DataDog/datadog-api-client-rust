// List situational knowledge returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::api_bits_security_analyst::ListSecurityAgentSituationalKnowledgeOptionalParams;

#[tokio::main]
async fn main() {
    // there is a valid "situational_knowledge" in the system
    let situational_knowledge_data_id = std::env::var("SITUATIONAL_KNOWLEDGE_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_security_agent_situational_knowledge", true);
    configuration
        .set_unstable_operation_enabled("v2.list_security_agent_situational_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .list_security_agent_situational_knowledge(
            ListSecurityAgentSituationalKnowledgeOptionalParams::default()
                .filter_id(vec![situational_knowledge_data_id.clone()]),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
