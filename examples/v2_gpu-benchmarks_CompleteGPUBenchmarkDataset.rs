// Complete a GPU benchmark dataset upload returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCompleteAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCompleteData;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCompleteRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkDatasetCompleteRequest::new(GpuBenchmarkDatasetCompleteData::new(
        GpuBenchmarkDatasetCompleteAttributes::new(3),
        Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
        GpuBenchmarkDatasetType::GPU_BENCHMARK_DATASETS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.complete_gpu_benchmark_dataset", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .complete_gpu_benchmark_dataset(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
