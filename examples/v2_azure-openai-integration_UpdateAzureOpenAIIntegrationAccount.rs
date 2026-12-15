// Update an Azure OpenAI integration account returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_azure_open_ai_integration::AzureOpenAIIntegrationAPI;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationUpdate;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthUpdate;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountSettingsUpdate;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountUpdateAttributes;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountUpdateData;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountUpdateRequest;
use datadog_api_client::datadogV2::model::IntegrationAccountType;

#[tokio::main]
async fn main() {
    let body =
        AzureOpenAIIntegrationAccountUpdateRequest::new(
            AzureOpenAIIntegrationAccountUpdateData::new(
                AzureOpenAIIntegrationAccountUpdateAttributes::new()
                    .authentication(
                        AzureOpenAIIntegrationAccountAuthenticationUpdate
                        ::AzureOpenAIIntegrationAccountBearerTokenAuthUpdate(
                            Box::new(
                                AzureOpenAIIntegrationAccountBearerTokenAuthUpdate::new(
                                    AzureOpenAIIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                ).token("your-token".to_string()),
                            ),
                        ),
                    )
                    .name("azure-openai-acme".to_string())
                    .settings(
                        AzureOpenAIIntegrationAccountSettingsUpdate::new()
                            .deployment_id("gpt-4o-evaluations".to_string())
                            .model_version("2024-08-01-preview".to_string())
                            .resource_id("my-openai-resource".to_string()),
                    ),
                "9e2b5d71-3c8a-4f16-b7d4-0a6e1c9f2d58".to_string(),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_azure_open_ai_integration_account", true);
    let api = AzureOpenAIIntegrationAPI::with_config(configuration);
    let resp = api
        .update_azure_open_ai_integration_account("account_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
