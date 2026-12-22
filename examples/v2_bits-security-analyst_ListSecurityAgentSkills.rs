// List skills returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_security_analyst::BitsSecurityAnalystAPI;
use datadog_api_client::datadogV2::api_bits_security_analyst::ListSecurityAgentSkillsOptionalParams;
use datadog_api_client::datadogV2::model::SecurityAgentSkillStatus;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = BitsSecurityAnalystAPI::with_config(configuration);
    let resp = api
        .list_security_agent_skills(
            ListSecurityAgentSkillsOptionalParams::default()
                .filter_status(SecurityAgentSkillStatus::DISABLED)
                .page_size(50),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
