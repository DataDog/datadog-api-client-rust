// Clear AWS intake mapping workload capabilities
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_authentication::CloudAuthenticationAPI;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingType;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateAttributes;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateData;
use datadog_api_client::datadogV2::model::AWSCloudAuthIntakeMappingUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "aws_cloud_auth_intake_mapping_with_par" in the system
    let aws_cloud_auth_intake_mapping_with_par_data_id =
        std::env::var("AWS_CLOUD_AUTH_INTAKE_MAPPING_WITH_PAR_DATA_ID").unwrap();
    let body =
        AWSCloudAuthIntakeMappingUpdateRequest::new(AWSCloudAuthIntakeMappingUpdateData::new(
            AWSCloudAuthIntakeMappingUpdateAttributes::new().capabilities(vec![]),
            AWSCloudAuthIntakeMappingType::AWS_CLOUD_AUTH_INTAKE_MAPPING,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_aws_cloud_auth_intake_mapping", true);
    let api = CloudAuthenticationAPI::with_config(configuration);
    let resp = api
        .update_aws_cloud_auth_intake_mapping(
            aws_cloud_auth_intake_mapping_with_par_data_id.clone(),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
