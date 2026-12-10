// Get periodic cluster autoscaling recommendations decodes a populated response
// filtered by cluster ID
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_orchestration::GetClusterAutoscalingPeriodicRecommendationsOptionalParams;
use datadog_api_client::datadogV2::api_orchestration::OrchestrationAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled(
        "v2.get_cluster_autoscaling_periodic_recommendations",
        true,
    );
    let api = OrchestrationAPI::with_config(configuration);
    let resp = api
        .get_cluster_autoscaling_periodic_recommendations(
            "sdk-test-cluster".to_string(),
            GetClusterAutoscalingPeriodicRecommendationsOptionalParams::default()
                .filter_cluster_id("6f1e3b63-10cc-4ca6-9d64-cf73f65ed54f".to_string()),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
