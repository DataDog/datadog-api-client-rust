// Update an AWS cloud authentication intake mapping returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_authentication::CloudAuthenticationAPI;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingType;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateAttributes;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateData;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateRequest;

#[tokio::main]
async fn main() {
    let body = AWSCloudAuthIntakeMappingUpdateRequest::new(
        AWSCloudAuthIntakeMappingUpdateData::new(
            AWSCloudAuthIntakeMappingUpdateAttributes::new()
                .arn_pattern(
                    "arn:aws:sts::123456789012:assumed-role/DatadogAgentRole/*".to_string(),
                )
                .capabilities(vec![
                    "par_enrollment".to_string(),
                    "remote_config".to_string(),
                ]),
            AWSCloudAuthIntakeMappingType::AWS_CLOUD_AUTH_INTAKE_MAPPING,
        )
        .id("c5c758c6-18c2-4484-ae3f-46b84128404a".to_string()),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_aws_cloud_auth_intake_mapping", true);
    let api = CloudAuthenticationAPI::with_config(configuration);
    let resp = api
        .update_aws_cloud_auth_intake_mapping("intake_mapping_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
