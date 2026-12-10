// Aggregate cost recommendations returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_cloud_cost_management::CloudCostManagementAPI;
use datadog_api_client::datadogV2::model::QuerySortOrder;
use datadog_api_client::datadogV2::model::RecommendationsAggregateCompute;
use datadog_api_client::datadogV2::model::RecommendationsAggregateFunction;
use datadog_api_client::datadogV2::model::RecommendationsAggregateGroupBy;
use datadog_api_client::datadogV2::model::RecommendationsAggregateRequest;
use datadog_api_client::datadogV2::model::RecommendationsAggregateRequestAttributes;
use datadog_api_client::datadogV2::model::RecommendationsAggregateRequestData;
use datadog_api_client::datadogV2::model::RecommendationsAggregateRequestDataType;
use datadog_api_client::datadogV2::model::RecommendationsAggregateSort;
use datadog_api_client::datadogV2::model::RecommendationsAggregateSortType;

#[tokio::main]
async fn main() {
    let body = RecommendationsAggregateRequest::new(RecommendationsAggregateRequestData::new(
        RecommendationsAggregateRequestAttributes::new(vec![
            RecommendationsAggregateCompute::new(RecommendationsAggregateFunction::SUM)
                .expression("@potential_daily_savings".to_string())
                .output("savings".to_string()),
            RecommendationsAggregateCompute::new(RecommendationsAggregateFunction::COUNT)
                .output("recs".to_string()),
        ])
        .filter("@status:Open".to_string())
        .group_by(vec![
            RecommendationsAggregateGroupBy::new("@cloud_provider".to_string())
                .limit(5)
                .sort(
                    RecommendationsAggregateSort::new()
                        .aggregation(RecommendationsAggregateFunction::SUM)
                        .expression("@potential_daily_savings".to_string())
                        .order(QuerySortOrder::DESC)
                        .type_(RecommendationsAggregateSortType::MEASURE),
                ),
            RecommendationsAggregateGroupBy::new("@resource_type".to_string())
                .limit(20)
                .sort(
                    RecommendationsAggregateSort::new()
                        .aggregation(RecommendationsAggregateFunction::SUM)
                        .expression("@potential_daily_savings".to_string())
                        .order(QuerySortOrder::DESC)
                        .type_(RecommendationsAggregateSortType::MEASURE),
                ),
        ]),
        RecommendationsAggregateRequestDataType::RECOMMENDATIONS_AGGREGATE_REQUEST,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.aggregate_cost_recommendations", true);
    let api = CloudCostManagementAPI::with_config(configuration);
    let resp = api.aggregate_cost_recommendations(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
