// Upload a GPU benchmark dataset part returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use std::fs;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.upload_gpu_benchmark_dataset_part", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .upload_gpu_benchmark_dataset_part(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            9223372036854775807,
            fs::read("gpu-benchmark-dataset-part.jsonl").unwrap(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
