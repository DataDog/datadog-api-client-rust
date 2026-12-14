// List OpenAI Audit Logs integration accounts returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_open_ai_audit_logs_integration::OpenAIAuditLogsIntegrationAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.list_open_ai_audit_logs_integration_accounts", true);
    let api = OpenAIAuditLogsIntegrationAPI::with_config(configuration);
    let resp = api.list_open_ai_audit_logs_integration_accounts().await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
