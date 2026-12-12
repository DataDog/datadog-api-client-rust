// Get the global knowledge returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_security_agent_global_knowledge", true);
    configuration.set_unstable_operation_enabled("v2.update_security_agent_global_knowledge", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.get_security_agent_global_knowledge().await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
