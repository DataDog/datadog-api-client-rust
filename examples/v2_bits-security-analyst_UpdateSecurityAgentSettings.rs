// Update Bits Security Analyst settings returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::model::SecurityAgentGroupingAction;
use datadog_api_client::datadogV2::model::SecurityAgentGroupingOnMatch;
use datadog_api_client::datadogV2::model::SecurityAgentGroupingSettings;
use datadog_api_client::datadogV2::model::SecurityAgentGroupingSettingsVersion;
use datadog_api_client::datadogV2::model::SecurityAgentGroupingStrategy;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsType;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateData;
use datadog_api_client::datadogV2::model::SecurityAgentSettingsUpdateRequest;

#[tokio::main]
async fn main() {
    let body = SecurityAgentSettingsUpdateRequest::new(SecurityAgentSettingsUpdateData::new(
        SecurityAgentSettingsUpdateAttributes::new()
            .activated(true)
            .benign_noise_threshold(30)
            .filter_query("env:prod".to_string())
            .grouping_settings(SecurityAgentGroupingSettings::new(
                vec![SecurityAgentGroupingStrategy::new(
                    SecurityAgentGroupingOnMatch::new(SecurityAgentGroupingAction::DEDUPE),
                    "strat-abc-123".to_string(),
                )],
                SecurityAgentGroupingSettingsVersion::ONE,
            ))
            .is_standalone(false)
            .min_filtered_pct(5)
            .min_severity(2),
        SecurityAgentSettingsType::SECURITY_AGENT_SETTINGS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_agent_settings", true);
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api.update_security_agent_settings(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
