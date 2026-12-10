// List GPU benchmark datasets returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::api_gpu_benchmarks::ListGPUBenchmarkDatasetsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_gpu_benchmark_datasets", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .list_gpu_benchmark_datasets(ListGPUBenchmarkDatasetsOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
