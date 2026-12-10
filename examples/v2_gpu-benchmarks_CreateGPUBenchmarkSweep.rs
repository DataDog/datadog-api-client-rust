// Start a GPU benchmark sweep returns "Accepted" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::CreateGPUBenchmarkSweepOptionalParams;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkSweepCreateAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkSweepCreateData;
use datadog_api_client::datadogV2::model::GpuBenchmarkSweepCreateRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkSweepKind;
use datadog_api_client::datadogV2::model::GpuBenchmarkSweepType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkSweepCreateRequest::new(GpuBenchmarkSweepCreateData::new(
        GpuBenchmarkSweepCreateAttributes::new(GpuBenchmarkSweepKind::SEARCH)
            .concurrency_levels(vec![1, 2, 4, 8, 16, 32, 64])
            .goodput_threshold(0.95 as f64)
            .max_concurrency(64)
            .min_concurrency(1),
        GpuBenchmarkSweepType::GPU_BENCHMARK_SWEEPS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_gpu_benchmark_sweep", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .create_gpu_benchmark_sweep(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            body,
            CreateGPUBenchmarkSweepOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
