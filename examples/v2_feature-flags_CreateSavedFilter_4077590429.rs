// Create a saved filter stores a saved list and migration metadata
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_feature_flags::FeatureFlagsAPI;
use datadog_api_client::datadogV2::model::CreateSavedFilterAttributes;
use datadog_api_client::datadogV2::model::CreateSavedFilterCreationType;
use datadog_api_client::datadogV2::model::CreateSavedFilterData;
use datadog_api_client::datadogV2::model::CreateSavedFilterRequest;
use datadog_api_client::datadogV2::model::SavedFilterConditionOperator;
use datadog_api_client::datadogV2::model::SavedFilterConditionRequest;
use datadog_api_client::datadogV2::model::SavedFilterDataType;
use datadog_api_client::datadogV2::model::SavedFilterTargetingRuleRequest;

#[tokio::main]
async fn main() {
    let body = CreateSavedFilterRequest::new(CreateSavedFilterData::new(
        CreateSavedFilterAttributes::new(
            "Test create saved filter Example-Feature-Flag".to_string(),
            vec![SavedFilterTargetingRuleRequest::new(vec![
                SavedFilterConditionRequest::new(
                    "test_saved_filter_example-feature-flag".to_string(),
                    SavedFilterConditionOperator::ONE_OF,
                    vec!["test-user-1".to_string(), "test-user-2".to_string()],
                ),
            ])],
        )
        .creation_type(Some(CreateSavedFilterCreationType::LIST))
        .description(Some("Synthetic migration test.".to_string()))
        .migration_metadata(serde_json::json!({
            "provider": "synthetic",
            "segment_key": "test-list"
        })),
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
