// Delete a GPU benchmark dataset returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;

#[tokio::main]
async fn main() {
    // there is a valid "gpu_benchmark_dataset" in the system
    let gpu_benchmark_dataset_data_id =
        uuid::Uuid::parse_str(&std::env::var("GPU_BENCHMARK_DATASET_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_gpu_benchmark_dataset", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .delete_gpu_benchmark_dataset(gpu_benchmark_dataset_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
