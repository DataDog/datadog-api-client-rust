// Delete a skill returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;

#[tokio::main]
async fn main() {
    // there is a valid "skill" in the system
    let skill_data_id = std::env::var("SKILL_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_security_agent_skill", true);
    configuration.set_unstable_operation_enabled("v2.delete_security_agent_skill", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.delete_security_agent_skill(skill_data_id.clone()).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
