// Get an integration connection returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .get_security_agent_integration_connection("aws".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
