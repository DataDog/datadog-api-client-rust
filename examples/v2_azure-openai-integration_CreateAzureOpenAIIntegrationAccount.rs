// Create an Azure OpenAI integration account returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_azure_open_ai_integration::AzureOpenAIIntegrationAPI;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationRequest;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthRequest;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthType;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountCreateAttributes;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountCreateData;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountCreateRequest;
use datadog_api_client::datadogV2::model::AzureOpenAIIntegrationAccountSettingsRequest;
use datadog_api_client::datadogV2::model::IntegrationAccountType;

#[tokio::main]
async fn main() {
    let body =
        AzureOpenAIIntegrationAccountCreateRequest::new(
            AzureOpenAIIntegrationAccountCreateData::new(
                AzureOpenAIIntegrationAccountCreateAttributes::new(
                    AzureOpenAIIntegrationAccountAuthenticationRequest
                    ::AzureOpenAIIntegrationAccountBearerTokenAuthRequest(
                        Box::new(
                            AzureOpenAIIntegrationAccountBearerTokenAuthRequest::new(
                                AzureOpenAIIntegrationAccountBearerTokenAuthType::BEARER_TOKEN,
                                "your-token".to_string(),
                            ),
                        ),
                    ),
                    "azure-openai-acme".to_string(),
                    AzureOpenAIIntegrationAccountSettingsRequest::new(
                        "gpt-4o-evaluations".to_string(),
                        "2024-08-01-preview".to_string(),
                        "my-openai-resource".to_string(),
                    ),
                ),
                IntegrationAccountType::INTEGRATION_ACCOUNT,
            ),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_azure_open_ai_integration_account", true);
    let api = AzureOpenAIIntegrationAPI::with_config(configuration);
    let resp = api.create_azure_open_ai_integration_account(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
