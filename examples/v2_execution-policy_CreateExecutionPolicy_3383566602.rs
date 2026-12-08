// Create an Azure execution policy with scope and account target returns
// "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_execution_policy::ExecutionPolicyAPI;
use datadog_api_client::datadogV2::model::ExecutionPolicyActionPattern;
use datadog_api_client::datadogV2::model::ExecutionPolicyAzureScope;
use datadog_api_client::datadogV2::model::ExecutionPolicyAzureScopeRule;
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
                vec!["com.datadoghq.azure.*".to_string()],
                ExecutionPolicyIntegration::INTEGRATION_AZURE,
            ),
            ExecutionPolicyEffect::DENY,
            "Cassette Azure Execution Policy exampleexecutionpolicy".to_string(),
        )
        .scope(
            ExecutionPolicyScope::new().azure(ExecutionPolicyAzureScope::new(vec![
                ExecutionPolicyAzureScopeRule::new(vec![
                    "11111111-1111-1111-1111-111111111111".to_string()
                ]),
            ])),
        )
        .targets(vec![ExecutionPolicyTarget::new(vec![
            "azure_client_id:33333333-3333-3333-3333-333333333333".to_string(),
            "azure_tenant_id:22222222-2222-2222-2222-222222222222".to_string(),
        ])
        .name(Some("Test Azure account".to_string()))]),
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
