// List Bits Security Analyst detection rules returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::api_bits_security_analyst::ListSecurityAgentDetectionRulesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .list_security_agent_detection_rules(
            ListSecurityAgentDetectionRulesOptionalParams::default().page_size(1),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
