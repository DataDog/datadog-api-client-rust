// Create a GPU benchmark dataset returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCreateAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCreateData;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetCreateRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetFormat;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetType;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetVolume;
use datadog_api_client::datadogV2::model::GpuBenchmarkLocation;
use datadog_api_client::datadogV2::model::GpuBenchmarkLocationType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkDatasetCreateRequest::new(GpuBenchmarkDatasetCreateData::new(
        GpuBenchmarkDatasetCreateAttributes::new(
            GpuBenchmarkDatasetFormat::MOONCAKE_TRACE,
            "Production chat traffic".to_string(),
        )
        .has_timestamps(true)
        .location(
            GpuBenchmarkLocation::new(GpuBenchmarkLocationType::DATADOG).orch_cluster_id(
                Uuid::parse_str("9f2b3c1e-6a2d-4c7e-9a1f-2b3c4d5e6f70").expect("invalid UUID"),
            ),
        )
        .volume(GpuBenchmarkDatasetVolume::new(
            "datadog-gpu-benchmark-datasets".to_string(),
            "2026-11/traces.jsonl".to_string(),
        )),
        GpuBenchmarkDatasetType::GPU_BENCHMARK_DATASETS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_gpu_benchmark_dataset", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api.create_gpu_benchmark_dataset(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
