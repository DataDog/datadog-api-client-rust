// Set an integration connection returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentIntegrationConnectionAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentIntegrationConnectionData;
use datadog_api_client::datadogV2::model::SecurityAgentIntegrationConnectionType;
use datadog_api_client::datadogV2::model::SecurityAgentIntegrationConnectionUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "action_connection" in the system
    let action_connection_data_id = std::env::var("ACTION_CONNECTION_DATA_ID").unwrap();
    let body = SecurityAgentIntegrationConnectionUpdateRequest::new(
        SecurityAgentIntegrationConnectionData::new(
            SecurityAgentIntegrationConnectionAttributes::new(action_connection_data_id.clone()),
            "aws".to_string(),
            SecurityAgentIntegrationConnectionType::INTEGRATION_CONNECTIONS,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .update_security_agent_integration_connection("aws".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
