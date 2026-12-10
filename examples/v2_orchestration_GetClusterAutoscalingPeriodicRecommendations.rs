// Get periodic cluster autoscaling recommendations returns "The latest
// recommendations, or an empty data array for a cluster that is not visible."
// response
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
            "cascl-sdk-missing-exampleorchestration".to_string(),
            GetClusterAutoscalingPeriodicRecommendationsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
