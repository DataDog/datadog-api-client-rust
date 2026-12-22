// Confirm deletion of an AI Gateway routing rule returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_ai_gateway::AIGatewayAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.confirm_ai_gateway_routing_rule_deletion", true);
    let api = AIGatewayAPI::with_config(configuration);
    let resp = api
        .confirm_ai_gateway_routing_rule_deletion("slug".to_string(), "version".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
