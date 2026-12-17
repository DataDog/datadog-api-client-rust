// Create an API data scanner returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_application_security::ApplicationSecurityAPI;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerCondition;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionOperator;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionOptions;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionParameters;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerCreateAttributes;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerCreateData;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerCreateRequest;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerTags;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerType;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = ApplicationSecurityDataScannerCreateRequest::new(
        ApplicationSecurityDataScannerCreateData::new(
            ApplicationSecurityDataScannerCreateAttributes::new(
                "My token scanner".to_string(),
                ApplicationSecurityDataScannerTags::new(
                    "credentials".to_string(),
                    "token".to_string(),
                )
                .additional_properties(BTreeMap::from([])),
            )
            .description("Finds API tokens in request and response parameters.".to_string())
            .key(ApplicationSecurityDataScannerCondition::new(
                ApplicationSecurityDataScannerConditionOperator::MATCH_REGEX,
                ApplicationSecurityDataScannerConditionParameters::new()
                    .list(vec!["api_token".to_string()])
                    .options(
                        ApplicationSecurityDataScannerConditionOptions::new()
                            .case_sensitive(false)
                            .min_length(8),
                    )
                    .regex("(?i)token".to_string()),
            ))
            .value(ApplicationSecurityDataScannerCondition::new(
                ApplicationSecurityDataScannerConditionOperator::MATCH_REGEX,
                ApplicationSecurityDataScannerConditionParameters::new()
                    .list(vec!["api_token".to_string()])
                    .options(
                        ApplicationSecurityDataScannerConditionOptions::new()
                            .case_sensitive(false)
                            .min_length(8),
                    )
                    .regex("(?i)token".to_string()),
            )),
            ApplicationSecurityDataScannerType::APPLICATION_SECURITY_DATA_SCANNER,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_application_security_data_scanner", true);
    let api = ApplicationSecurityAPI::with_config(configuration);
    let resp = api.create_application_security_data_scanner(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
