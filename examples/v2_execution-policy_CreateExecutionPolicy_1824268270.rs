// Create an AWS execution policy with scope and account target returns "Created"
// response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_execution_policy::ExecutionPolicyAPI;
use datadog_api_client::datadogV2::model::ExecutionPolicyAWSScope;
use datadog_api_client::datadogV2::model::ExecutionPolicyAWSScopeRule;
use datadog_api_client::datadogV2::model::ExecutionPolicyActionPattern;
use datadog_api_client::datadogV2::model::ExecutionPolicyCreateRequest;
use datadog_api_client::datadogV2::model::ExecutionPolicyCreateRequestData;
use datadog_api_client::datadogV2::model::ExecutionPolicyEffect;
use datadog_api_client::datadogV2::model::ExecutionPolicyIntegration;
use datadog_api_client::datadogV2::model::ExecutionPolicyScope;
use datadog_api_client::datadogV2::model::ExecutionPolicyTarget;
use datadog_api_client::datadogV2::model::ExecutionPolicyType;
use datadog_api_client::datadogV2::model::ExecutionPolicyWriteAttributes;

#[tokio::main]
async fn main() {
    let body = ExecutionPolicyCreateRequest::new(ExecutionPolicyCreateRequestData::new(
        ExecutionPolicyWriteAttributes::new(
            ExecutionPolicyActionPattern::new(
                vec!["com.datadoghq.aws.s3.listS3Buckets".to_string()],
                ExecutionPolicyIntegration::INTEGRATION_AWS,
            ),
            ExecutionPolicyEffect::DENY,
            "Cassette AWS Execution Policy exampleexecutionpolicy".to_string(),
        )
        .scope(
            ExecutionPolicyScope::new().aws(ExecutionPolicyAWSScope::new(vec![
                ExecutionPolicyAWSScopeRule::new(vec!["us-east-1".to_string()]),
            ])),
        )
        .targets(vec![ExecutionPolicyTarget::new(vec![
            "aws_integration_id:34d69378-e778-4bfc-a513-4c8b49ca2676".to_string(),
        ])
        .name(Some("Test AWS account".to_string()))]),
        ExecutionPolicyType::EXECUTION_POLICY,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_execution_policy", true);
    let api = ExecutionPolicyAPI::with_config(configuration);
    let resp = api.create_execution_policy(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
