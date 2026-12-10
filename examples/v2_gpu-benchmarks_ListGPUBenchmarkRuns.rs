// List the runs of a GPU benchmark returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::api_gpu_benchmarks::ListGPUBenchmarkRunsOptionalParams;

#[tokio::main]
async fn main() {
    // there is a valid "gpu_benchmark" in the system
    let gpu_benchmark_data_id =
        uuid::Uuid::parse_str(&std::env::var("GPU_BENCHMARK_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_gpu_benchmark_runs", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .list_gpu_benchmark_runs(
            gpu_benchmark_data_id.clone(),
            ListGPUBenchmarkRunsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
