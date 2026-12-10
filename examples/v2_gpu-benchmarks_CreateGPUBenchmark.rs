// Create a GPU benchmark returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkCreateAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkCreateData;
use datadog_api_client::datadogV2::model::GpuBenchmarkCreateRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkDatasetReplay;
use datadog_api_client::datadogV2::model::GpuBenchmarkDeployment;
use datadog_api_client::datadogV2::model::GpuBenchmarkDeploymentSource;
use datadog_api_client::datadogV2::model::GpuBenchmarkDeploymentTagKey;
use datadog_api_client::datadogV2::model::GpuBenchmarkDistribution;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointInput;
use datadog_api_client::datadogV2::model::GpuBenchmarkGpu;
use datadog_api_client::datadogV2::model::GpuBenchmarkHeaderInput;
use datadog_api_client::datadogV2::model::GpuBenchmarkLocation;
use datadog_api_client::datadogV2::model::GpuBenchmarkLocationType;
use datadog_api_client::datadogV2::model::GpuBenchmarkScenario;
use datadog_api_client::datadogV2::model::GpuBenchmarkScenarioContext;
use datadog_api_client::datadogV2::model::GpuBenchmarkScenarioName;
use datadog_api_client::datadogV2::model::GpuBenchmarkScheduleInput;
use datadog_api_client::datadogV2::model::GpuBenchmarkTargets;
use datadog_api_client::datadogV2::model::GpuBenchmarkType;
use datadog_api_client::datadogV2::model::GpuBenchmarkWorkload;
use datadog_api_client::datadogV2::model::GpuBenchmarkWorkloadDataset;
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkCreateRequest::new(GpuBenchmarkCreateData::new(
        GpuBenchmarkCreateAttributes::new(
            GpuBenchmarkEndpointInput::new(
                "meta-llama/Llama-3.1-8B-Instruct".to_string(),
                "https://inference.example.com/v1".to_string(),
            )
            .extra_body(BTreeMap::from([
                ("temperature".to_string(), Value::from(0)),
                ("top_p".to_string(), Value::from(1)),
            ]))
            .headers(vec![GpuBenchmarkHeaderInput::new(
                "Authorization".to_string(),
            )
            .value("Bearer <token>".to_string())])
            .server_metrics_urls(vec![
                "http://llama-70b-vllm-worker.inference.svc:8000/metrics".to_string(),
            ])
            .streaming(true),
            "Llama 70B on H100".to_string(),
        )
        .deployment(
            GpuBenchmarkDeployment::new(
                "llama-70b-vllm".to_string(),
                GpuBenchmarkDeploymentSource::VLLM,
                GpuBenchmarkDeploymentTagKey::SERVICE,
            )
            .datacenter("us-east-1".to_string())
            .env("prod".to_string())
            .namespace("inference".to_string()),
        )
        .gpu(
            GpuBenchmarkGpu::new()
                .count(8)
                .hour_price_usd(5.5 as f64)
                .type_("B200".to_string()),
        )
        .location(
            GpuBenchmarkLocation::new(GpuBenchmarkLocationType::DATADOG).orch_cluster_id(
                Uuid::parse_str("9f2b3c1e-6a2d-4c7e-9a1f-2b3c4d5e6f70").expect("invalid UUID"),
            ),
        )
        .max_duration_seconds(600)
        .schedule(
            GpuBenchmarkScheduleInput::new()
                .cron("0 6 * * *".to_string())
                .paused(false),
        )
        .tags(vec![
            "team:inference".to_string(),
            "cost_center:ml-platform".to_string(),
        ])
        .targets(
            GpuBenchmarkTargets::new()
                .itl_ms(50.0 as f64)
                .ttft_ms(500.0 as f64),
        )
        .workload(
            GpuBenchmarkWorkload::new(
                8,
                GpuBenchmarkDistribution::new(1024).stddev(0),
                GpuBenchmarkDistribution::new(1024).stddev(0),
                1000,
                10,
            )
            .dataset(
                GpuBenchmarkWorkloadDataset::new(
                    Uuid::parse_str("3f8b2c1e-6d4a-4e9b-8c7f-1a2b3c4d5e6f").expect("invalid UUID"),
                )
                .replay(GpuBenchmarkDatasetReplay::CONCURRENCY),
            )
            .dataset_entries(1000)
            .force_min_tokens(false)
            .random_seed(42)
            .scenario(
                GpuBenchmarkScenario::new(GpuBenchmarkScenarioName::AGENTX)
                    .context(GpuBenchmarkScenarioContext::CONTEXT_1M)
                    .duration_seconds(1800),
            )
            .turns(GpuBenchmarkDistribution::new(1024).stddev(0))
            .warmup_concurrency(4),
        ),
        GpuBenchmarkType::GPU_BENCHMARKS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_gpu_benchmark", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api.create_gpu_benchmark(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
