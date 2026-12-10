// Update a GPU benchmark returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkType;
use datadog_api_client::datadogV2::model::GpuBenchmarkUpdateAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkUpdateData;
use datadog_api_client::datadogV2::model::GpuBenchmarkUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "gpu_benchmark" in the system
    let gpu_benchmark_data_id =
        uuid::Uuid::parse_str(&std::env::var("GPU_BENCHMARK_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body = GpuBenchmarkUpdateRequest::new(GpuBenchmarkUpdateData::new(
        GpuBenchmarkUpdateAttributes::new().name("Example-GPU-Benchmark-renamed".to_string()),
        gpu_benchmark_data_id.clone(),
        GpuBenchmarkType::GPU_BENCHMARKS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_gpu_benchmark", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .update_gpu_benchmark(gpu_benchmark_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
