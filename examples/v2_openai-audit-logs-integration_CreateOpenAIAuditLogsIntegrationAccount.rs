// Create an OpenAI Audit Logs integration account returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_open_ai_audit_logs_integration::OpenAIAuditLogsIntegrationAPI;
use datadog_api_client::datadogV2::model::IntegrationAccountType;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountAuthenticationRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountBearerTokenAuthRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountCreateAttributes;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountCreateData;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountCreateRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationDataflowsRequest;

#[tokio::main]
async fn main() {
    let body =
        OpenAIAuditLogsIntegrationAccountCreateRequest::new(
            OpenAIAuditLogsIntegrationAccountCreateData::new(
                OpenAIAuditLogsIntegrationAccountCreateAttributes::new(
                    OpenAIAuditLogsIntegrationAccountAuthenticationRequest
                    ::OpenAIAuditLogsIntegrationAccountBearerTokenAuthRequest(
                        Box::new(
                            OpenAIAuditLogsIntegrationAccountBearerTokenAuthRequest::new(
                                OpenAIAuditLogsIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                "your-token".to_string(),
                            ),
                        ),
                    ),
                    OpenAIAuditLogsIntegrationDataflowsRequest::new(
                        OpenAIAuditLogsAuditLogsIntegrationDataflowRequest::new(true),
                    ),
                    "openai-audit-logs-acme".to_string(),
                ),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_open_ai_audit_logs_integration_account", true);
    let api = OpenAIAuditLogsIntegrationAPI::with_config(configuration);
    let resp = api
        .create_open_ai_audit_logs_integration_account(body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
