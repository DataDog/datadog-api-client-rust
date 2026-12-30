// Update the Bits Security Analyst settings returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentMinimumSeverity;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsType;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateRequest;

#[tokio::main]
async fn main() {
    let body = SecurityAgentSettingsUpdateRequest::new(SecurityAgentSettingsUpdateData::new(
        SecurityAgentSettingsUpdateAttributes::new()
            .minimum_severity(SecurityAgentMinimumSeverity::MEDIUM)
            .query_filter("source:cloudtrail".to_string()),
        SecurityAgentSettingsType::SETTINGS,
    ));
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.update_security_agent_settings(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
