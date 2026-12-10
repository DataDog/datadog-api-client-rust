// Validate AWS managed policy returns "AWS managed policy validation result"
// response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_aws_integration::AWSIntegrationAPI;
use datadog_api_client::datadogV2::model::AWSManagedPolicyValidationRequest;
use datadog_api_client::datadogV2::model::AWSManagedPolicyValidationRequestAttributes;
use datadog_api_client::datadogV2::model::AWSManagedPolicyValidationRequestData;
use datadog_api_client::datadogV2::model::AWSManagedPolicyValidationType;

#[tokio::main]
async fn main() {
    let body = AWSManagedPolicyValidationRequest::new(AWSManagedPolicyValidationRequestData::new(
        AWSManagedPolicyValidationRequestAttributes::new(
            "123456789012".to_string(),
            "SecurityAudit".to_string(),
        ),
        AWSManagedPolicyValidationType::MANAGED_POLICY_VALIDATION,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.validate_aws_managed_policy", true);
    let api = AWSIntegrationAPI::with_config(configuration);
    let resp = api.validate_aws_managed_policy(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
