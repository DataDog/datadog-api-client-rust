// Update an OpenAI Audit Logs integration account returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_open_ai_audit_logs_integration::OpenAIAuditLogsIntegrationAPI;
use datadog_api_client::datadogV2::model::IntegrationAccountType;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountAuthenticationUpdate;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountBearerTokenAuthUpdate;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountUpdateAttributes;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountUpdateData;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationAccountUpdateRequest;
use datadog_api_client::datadogV2::model::OpenAIAuditLogsIntegrationDataflowsRequest;

#[tokio::main]
async fn main() {
    let body =
        OpenAIAuditLogsIntegrationAccountUpdateRequest::new(
            OpenAIAuditLogsIntegrationAccountUpdateData::new(
                OpenAIAuditLogsIntegrationAccountUpdateAttributes::new()
                    .authentication(
                        OpenAIAuditLogsIntegrationAccountAuthenticationUpdate
                        ::OpenAIAuditLogsIntegrationAccountBearerTokenAuthUpdate(
                            Box::new(
                                OpenAIAuditLogsIntegrationAccountBearerTokenAuthUpdate::new(
                                    OpenAIAuditLogsIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                ).token("your-token".to_string()),
                            ),
                        ),
                    )
                    .dataflows(
                        OpenAIAuditLogsIntegrationDataflowsRequest::new(
                            OpenAIAuditLogsAuditLogsIntegrationDataflowRequest::new(true),
                        ),
                    )
                    .name("openai-audit-logs-acme".to_string()),
                "4c7e9a21-6f3d-4b8e-a5c2-9d1e7f0b3a64".to_string(),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_open_ai_audit_logs_integration_account", true);
    let api = OpenAIAuditLogsIntegrationAPI::with_config(configuration);
    let resp = api
        .update_open_ai_audit_logs_integration_account("account_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
