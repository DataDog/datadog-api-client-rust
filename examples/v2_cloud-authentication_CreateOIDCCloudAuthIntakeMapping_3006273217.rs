// Create a Custom OIDC intake mapping with workload capabilities
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_authentication::CloudAuthenticationAPI;
use datadog_api_client::datadogV2::model::OIDCCloudAuthClaimMatchMode;
use datadog_api_client::datadogV2::model::OIDCCloudAuthClaimMatcherCreate;
use datadog_api_client::datadogV2::model::OIDCCloudAuthIntakeMappingCreateAttributes;
use datadog_api_client::datadogV2::model::OIDCCloudAuthIntakeMappingCreateData;
use datadog_api_client::datadogV2::model::OIDCCloudAuthIntakeMappingCreateRequest;
use datadog_api_client::datadogV2::model::OIDCCloudAuthIntakeMappingType;

#[tokio::main]
async fn main() {
    // there is a valid "oidc_cloud_auth_provider" in the system
    let oidc_cloud_auth_provider_data_id =
        uuid::Uuid::parse_str(&std::env::var("OIDC_CLOUD_AUTH_PROVIDER_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body =
        OIDCCloudAuthIntakeMappingCreateRequest::new(OIDCCloudAuthIntakeMappingCreateData::new(
            OIDCCloudAuthIntakeMappingCreateAttributes::new(
                oidc_cloud_auth_provider_data_id.clone(),
            )
            .capabilities(vec!["par_enrollment".to_string()])
            .claim_matchers(vec![OIDCCloudAuthClaimMatcherCreate::new(
                "sub".to_string(),
                vec!["system:serviceaccount:agents:example-par-agent".to_string()],
            )
            .mode(OIDCCloudAuthClaimMatchMode::EXACT)]),
            OIDCCloudAuthIntakeMappingType::CUSTOM_OIDC_INTAKE_MAPPING,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_oidc_cloud_auth_intake_mapping", true);
    let api = CloudAuthenticationAPI::with_config(configuration);
    let resp = api.create_oidc_cloud_auth_intake_mapping(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
