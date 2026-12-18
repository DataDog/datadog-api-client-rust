// Update an OpenAI Compliance integration account returns "OK" response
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
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountAuthenticationUpdate;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountSettingsUpdate;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountUpdateAttributes;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountUpdateData;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationAccountUpdateRequest;
use datadog_api_client::datadogV2::model::OpenAIComplianceIntegrationDataflowsRequest;

#[tokio::main]
async fn main() {
    let body =
        OpenAIComplianceIntegrationAccountUpdateRequest::new(
            OpenAIComplianceIntegrationAccountUpdateData::new(
                OpenAIComplianceIntegrationAccountUpdateAttributes::new()
                    .authentication(
                        OpenAIComplianceIntegrationAccountAuthenticationUpdate
                        ::OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate(
                            Box::new(
                                OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate::new(
                                    OpenAIComplianceIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                ).token("your-token".to_string()),
                            ),
                        ),
                    )
                    .dataflows(
                        OpenAIComplianceIntegrationDataflowsRequest::new()
                            .openai_compliance_agent_console(
                                OpenAIComplianceAgentConsoleIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_app_auth_logs(
                                OpenAIComplianceAppAuthLogsIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_app_logs(OpenAIComplianceAppLogsIntegrationDataflowRequest::new(true))
                            .openai_compliance_audit_logs(
                                OpenAIComplianceAuditLogsIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_auth_logs(
                                OpenAIComplianceAuthLogsIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_codex_logs(
                                OpenAIComplianceCodexLogsIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_codex_security_logs(
                                OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest::new(true),
                            )
                            .openai_compliance_conversation_messages(
                                OpenAIComplianceConversationMessagesIntegrationDataflowRequest::new(true),
                            ),
                    )
                    .name("openai-compliance-acme".to_string())
                    .settings(
                        OpenAIComplianceIntegrationAccountSettingsUpdate
                        ::new().openai_compliance_workspace_id("11111111-aaaa-bbbb-cccc-dddddddddddd".to_string()),
                    ),
                "6d4a9e13-2b7c-4f85-a1e9-3c0b8d5f7a26".to_string(),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_open_ai_compliance_integration_account", true);
    let api = OpenAIComplianceIntegrationAPI::with_config(configuration);
    let resp = api
        .update_open_ai_compliance_integration_account("account_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
