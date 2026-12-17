// Update an API data scanner returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_application_security::ApplicationSecurityAPI;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerCondition;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionOperator;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionOptions;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerConditionParameters;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerTags;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerType;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerUpdateAttributes;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerUpdateData;
use datadog_api_client::datadogV2::model::ApplicationSecurityDataScannerUpdateRequest;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = ApplicationSecurityDataScannerUpdateRequest::new(
        ApplicationSecurityDataScannerUpdateData::new(
            ApplicationSecurityDataScannerUpdateAttributes::new(false)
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
                .name("My token scanner".to_string())
                .tags(
                    ApplicationSecurityDataScannerTags::new(
                        "credentials".to_string(),
                        "token".to_string(),
                    )
                    .additional_properties(BTreeMap::from([])),
                )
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
            "2f2d5b2e-3f6a-4c8e-9a51-0b7d4c1e8f20".to_string(),
            ApplicationSecurityDataScannerType::APPLICATION_SECURITY_DATA_SCANNER,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_application_security_data_scanner", true);
    let api = ApplicationSecurityAPI::with_config(configuration);
    let resp = api
        .update_application_security_data_scanner("scanner_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
