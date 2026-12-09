// Search cost recommendations returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_cost_management::CloudCostManagementAPI;
use datadog_api_client::datadogV2::api_cloud_cost_management::SearchCostRecommendationsOptionalParams;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequest;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequestData;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequestDataAttributes;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequestDataType;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequestScope;
use datadog_api_client::datadogV2::model::RecommendationsFilterRequestSortItems;

#[tokio::main]
async fn main() {
    let body = RecommendationsFilterRequest::new(
        RecommendationsFilterRequestData::new(
            RecommendationsFilterRequestDataType::RECOMMENDATIONS_FILTER,
        )
        .attributes(
            RecommendationsFilterRequestDataAttributes::new()
                .projection(vec!["@recommender.id".to_string(), "env".to_string()])
                .scope(RecommendationsFilterRequestScope::CCM)
                .sort(vec![RecommendationsFilterRequestSortItems::new(
                    "DESC".to_string(),
                )
                .expression("@potential_daily_savings".to_string())]),
        )
        .id("@resource_table:aws_ec2_instance".to_string()),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.search_cost_recommendations", true);
    let api = CloudCostManagementAPI::with_config(configuration);
    let resp = api
        .search_cost_recommendations(body, SearchCostRecommendationsOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
