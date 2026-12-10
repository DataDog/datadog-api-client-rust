// Set an action connection binding returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentActionConnectionType;
use datadog_api_client::datadogV2::model::SecurityAgentActionConnectionUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentActionConnectionUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentActionConnectionUpdateRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = SecurityAgentActionConnectionUpdateRequest::new(
        SecurityAgentActionConnectionUpdateData::new(
            SecurityAgentActionConnectionUpdateAttributes::new(
                Uuid::parse_str("3f2504e0-4f89-11d3-9a0c-0305e82c3301").expect("invalid UUID"),
            ),
            SecurityAgentActionConnectionType::ACTION_CONNECTION_BINDING,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_security_agent_action_connection", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_action_connection("urlscan".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
