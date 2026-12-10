// Declare a run's endpoint configuration returns "OK" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkConfigGroupRole;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigData;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigGroup;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigSetting;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigSource;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointConfigType;
use datadog_api_client::datadogV2::model::GpuBenchmarkInferenceEngine;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkEndpointConfigRequest::new(GpuBenchmarkEndpointConfigData::new(
        GpuBenchmarkEndpointConfigAttributes::new(
            vec![GpuBenchmarkEndpointConfigGroup::new(
                GpuBenchmarkConfigGroupRole::AGGREGATED,
                vec![GpuBenchmarkEndpointConfigSetting::new(
                    "engine.hicache_size".to_string(),
                    "120".to_string(),
                )],
            )
            .block_size(16)
            .data_parallel(1)
            .expert_parallel(1)
            .gpu_memory_utilization(0.9 as f64)
            .gpu_model("NVIDIA H100 80GB HBM3".to_string())
            .gpus_per_replica(8)
            .image("vllm/vllm-openai:v0.6.3".to_string())
            .instance_type("p5.48xlarge".to_string())
            .kv_cache_dtype("fp8".to_string())
            .kv_cache_size_tokens(1048576)
            .kv_offloading("lmcache".to_string())
            .max_batched_tokens(8192)
            .max_model_len(131072)
            .max_num_seqs(256)
            .pipeline_parallel(1)
            .prefix_caching(true)
            .quantization("fp8".to_string())
            .replicas(2)
            .speculative_decoding("eagle".to_string())
            .tensor_parallel(8)],
            GpuBenchmarkEndpointConfigSource::BASETEN_API,
        )
        .captured_at(
            DateTime::parse_from_rfc3339("2026-11-23T15:00:00+00:00")
                .expect("Failed to parse datetime")
                .with_timezone(&Utc),
        )
        .engine(GpuBenchmarkInferenceEngine::VLLM)
        .engine_version("a6a8c560".to_string())
        .model("datadog/scout-1.0".to_string()),
        Uuid::parse_str("0c1d2e3f-4a5b-4c6d-8e7f-a0b1c2d3e4f5").expect("invalid UUID"),
        GpuBenchmarkEndpointConfigType::GPU_BENCHMARK_ENDPOINT_CONFIGS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.declare_gpu_benchmark_run_endpoint_config", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api
        .declare_gpu_benchmark_run_endpoint_config(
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
