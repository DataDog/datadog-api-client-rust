// Test the connection to an endpoint returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_gpu_benchmarks::GPUBenchmarksAPI;
use datadog_api_client::datadogV2::model::GpuBenchmarkConnectionTestCreateAttributes;
use datadog_api_client::datadogV2::model::GpuBenchmarkConnectionTestCreateData;
use datadog_api_client::datadogV2::model::GpuBenchmarkConnectionTestRequest;
use datadog_api_client::datadogV2::model::GpuBenchmarkConnectionTestType;
use datadog_api_client::datadogV2::model::GpuBenchmarkEndpointInput;
use datadog_api_client::datadogV2::model::GpuBenchmarkHeaderInput;
use serde_json::Value;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() {
    let body = GpuBenchmarkConnectionTestRequest::new(GpuBenchmarkConnectionTestCreateData::new(
        GpuBenchmarkConnectionTestCreateAttributes::new(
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
        ),
        GpuBenchmarkConnectionTestType::GPU_BENCHMARK_CONNECTION_TESTS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.test_gpu_benchmark_connection", true);
    let api = GPUBenchmarksAPI::with_config(configuration);
    let resp = api.test_gpu_benchmark_connection(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
