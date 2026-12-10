// Create a saved filter returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_feature_flags::FeatureFlagsAPI;
use datadog_api_client::datadogV2::model::CreateSavedFilterAttributes;
use datadog_api_client::datadogV2::model::CreateSavedFilterData;
use datadog_api_client::datadogV2::model::CreateSavedFilterRequest;
use datadog_api_client::datadogV2::model::SavedFilterConditionOperator;
use datadog_api_client::datadogV2::model::SavedFilterConditionRequest;
use datadog_api_client::datadogV2::model::SavedFilterCreationType;
use datadog_api_client::datadogV2::model::SavedFilterDataType;
use datadog_api_client::datadogV2::model::SavedFilterTargetingRuleRequest;
use serde_json::Value;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = CreateSavedFilterRequest::new(CreateSavedFilterData::new(
        CreateSavedFilterAttributes::new(
            "Early access users".to_string(),
            vec![SavedFilterTargetingRuleRequest::new(vec![
                SavedFilterConditionRequest::new(
                    "user_id".to_string(),
                    SavedFilterConditionOperator::ONE_OF,
                    vec!["test-user-1".to_string(), "test-user-2".to_string()],
                ),
            ])],
        )
        .creation_type(SavedFilterCreationType::RULES)
        .description("Users selected by email address or organization ID.".to_string())
        .migration_metadata(BTreeMap::from([
            ("provider".to_string(), Value::from("launchdarkly")),
            ("segment_key".to_string(), Value::from("early-access-users")),
        ])),
        SavedFilterDataType::SAVED_FILTERS,
    ));
    let configuration = datadog::Configuration::new();
    let api = FeatureFlagsAPI::with_config(configuration);
    let resp = api.create_saved_filter(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
