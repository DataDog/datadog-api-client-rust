// Create an OpenAI Compliance integration account returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_open_ai_compliance_integration::OpenAIComplianceIntegrationAPI;
use datadog_api_client::datadogV2::model::IntegrationAccountType;
use datadog_api_client::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountAuthenticationRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountCreateAttributes;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountCreateData;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountCreateRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountSettingsRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationDataflowsRequest;

#[tokio::main]
async fn main() {
    let body =
        OpenAIComplianceIntegrationAccountCreateRequest::new(
            OpenAIComplianceIntegrationAccountCreateData::new(
                OpenAIComplianceIntegrationAccountCreateAttributes::new(
                    OpenAIComplianceIntegrationAccountAuthenticationRequest
                    ::OpenAIComplianceIntegrationAccountBearerTokenAuthRequest(
                        Box::new(
                            OpenAIComplianceIntegrationAccountBearerTokenAuthRequest::new(
                                OpenAIComplianceIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                "your-token".to_string(),
                            ),
                        ),
                    ),
                    "openai-compliance-acme".to_string(),
                    OpenAIComplianceIntegrationAccountSettingsRequest::new(
                        "11111111-aaaa-bbbb-cccc-dddddddddddd".to_string(),
                    ),
                ).dataflows(
                    OpenAIComplianceIntegrationDataflowsRequest::new()
                        .openai_compliance_agent_console(
                            OpenAIComplianceAgentConsoleIntegrationDataflowRequest::new(true),
                        )
                        .openai_compliance_app_auth_logs(
                            OpenAIComplianceAppAuthLogsIntegrationDataflowRequest::new(true),
                        )
                        .openai_compliance_app_logs(OpenAIComplianceAppLogsIntegrationDataflowRequest::new(true))
                        .openai_compliance_audit_logs(OpenAIComplianceAuditLogsIntegrationDataflowRequest::new(true))
                        .openai_compliance_auth_logs(OpenAIComplianceAuthLogsIntegrationDataflowRequest::new(true))
                        .openai_compliance_codex_logs(OpenAIComplianceCodexLogsIntegrationDataflowRequest::new(true))
                        .openai_compliance_codex_security_logs(
                            OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest::new(true),
                        )
                        .openai_compliance_conversation_messages(
                            OpenAIComplianceConversationMessagesIntegrationDataflowRequest::new(true),
                        ),
                ),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_open_ai_compliance_integration_account", true);
    let api = OpenAIComplianceIntegrationAPI::with_config(configuration);
    let resp = api
        .create_open_ai_compliance_integration_account(body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
