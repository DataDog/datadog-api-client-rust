// Delete a situational knowledge entry returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;

#[tokio::main]
async fn main() {
    // there is a valid "situational_knowledge" in the system
    let situational_knowledge_data_id = std::env::var("SITUATIONAL_KNOWLEDGE_DATA_ID").unwrap();
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .delete_security_agent_situational_knowledge(situational_knowledge_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
