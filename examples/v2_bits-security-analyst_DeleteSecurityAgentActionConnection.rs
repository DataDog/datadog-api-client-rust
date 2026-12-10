// Delete an action connection binding returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.delete_security_agent_action_connection", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .delete_security_agent_action_connection("urlscan".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
