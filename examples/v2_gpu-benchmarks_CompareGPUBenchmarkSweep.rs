// Compare a GPU benchmark sweep returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::CompareGPUBenchmarkSweepOptionalParams;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.compare_gpu_benchmark_sweep", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .compare_gpu_benchmark_sweep(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            CompareGPUBenchmarkSweepOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
