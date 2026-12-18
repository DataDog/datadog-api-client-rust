// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// CompareGPUBenchmarkRunOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::compare_gpu_benchmark_run`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CompareGPUBenchmarkRunOptionalParams {
    /// The run to compare with.
    pub with: Option<uuid::Uuid>,
}

impl CompareGPUBenchmarkRunOptionalParams {
    /// The run to compare with.
    pub fn with(mut self, value: uuid::Uuid) -> Self {
        self.with = Some(value);
        self
    }
}

/// CompareGPUBenchmarkSweepOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::compare_gpu_benchmark_sweep`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CompareGPUBenchmarkSweepOptionalParams {
    /// The sweep to compare with.
    pub with: Option<uuid::Uuid>,
}

impl CompareGPUBenchmarkSweepOptionalParams {
    /// The sweep to compare with.
    pub fn with(mut self, value: uuid::Uuid) -> Self {
        self.with = Some(value);
        self
    }
}

/// CreateGPUBenchmarkRunOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::create_gpu_benchmark_run`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CreateGPUBenchmarkRunOptionalParams {
    /// A request with the same key as an earlier one for this benchmark returns the outcome of that request instead of starting another.
    pub idempotency_key: Option<String>,
}

impl CreateGPUBenchmarkRunOptionalParams {
    /// A request with the same key as an earlier one for this benchmark returns the outcome of that request instead of starting another.
    pub fn idempotency_key(mut self, value: String) -> Self {
        self.idempotency_key = Some(value);
        self
    }
}

/// CreateGPUBenchmarkSweepOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::create_gpu_benchmark_sweep`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CreateGPUBenchmarkSweepOptionalParams {
    /// A request with the same key as an earlier one for this benchmark returns the outcome of that request instead of starting another.
    pub idempotency_key: Option<String>,
}

impl CreateGPUBenchmarkSweepOptionalParams {
    /// A request with the same key as an earlier one for this benchmark returns the outcome of that request instead of starting another.
    pub fn idempotency_key(mut self, value: String) -> Self {
        self.idempotency_key = Some(value);
        self
    }
}

/// ImportGPUBenchmarkRunOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::import_gpu_benchmark_run`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ImportGPUBenchmarkRunOptionalParams {
    /// The run's AIPerf summary file, `profile_export_aiperf.json`, from AIPerf 0.13 or later. Required.
    pub file: Option<Vec<u8>>,
    /// The UTC offset of the file's `start_time` and `end_time` when they have none, from `-12:00` to
    /// `+14:00`. Times with an offset keep it. Defaults to UTC.
    pub utc_offset: Option<String>,
}

impl ImportGPUBenchmarkRunOptionalParams {
    /// The run's AIPerf summary file, `profile_export_aiperf.json`, from AIPerf 0.13 or later. Required.
    pub fn file(mut self, value: Vec<u8>) -> Self {
        self.file = Some(value);
        self
    }
    /// The UTC offset of the file's `start_time` and `end_time` when they have none, from `-12:00` to
    /// `+14:00`. Times with an offset keep it. Defaults to UTC.
    pub fn utc_offset(mut self, value: String) -> Self {
        self.utc_offset = Some(value);
        self
    }
}

/// ListGPUBenchmarkDatasetsOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::list_gpu_benchmark_datasets`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListGPUBenchmarkDatasetsOptionalParams {
    /// Maximum number of datasets to return, up to 200.
    pub page_limit: Option<i64>,
    /// Number of datasets to skip.
    pub page_offset: Option<i64>,
}

impl ListGPUBenchmarkDatasetsOptionalParams {
    /// Maximum number of datasets to return, up to 200.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of datasets to skip.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// ListGPUBenchmarkRunsOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::list_gpu_benchmark_runs`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListGPUBenchmarkRunsOptionalParams {
    /// Only return the runs of this sweep.
    pub filter_sweep_id: Option<uuid::Uuid>,
    /// Maximum number of runs to return.
    pub page_limit: Option<i64>,
    /// Number of runs to skip.
    pub page_offset: Option<i64>,
}

impl ListGPUBenchmarkRunsOptionalParams {
    /// Only return the runs of this sweep.
    pub fn filter_sweep_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_sweep_id = Some(value);
        self
    }
    /// Maximum number of runs to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of runs to skip.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// ListGPUBenchmarkSweepsOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::list_gpu_benchmark_sweeps`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListGPUBenchmarkSweepsOptionalParams {
    /// Maximum number of sweeps to return.
    pub page_limit: Option<i64>,
    /// Number of sweeps to skip.
    pub page_offset: Option<i64>,
}

impl ListGPUBenchmarkSweepsOptionalParams {
    /// Maximum number of sweeps to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of sweeps to skip.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// ListGPUBenchmarksOptionalParams is a struct for passing parameters to the method [`GPUBenchmarksAPI::list_gpu_benchmarks`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListGPUBenchmarksOptionalParams {
    /// Only return benchmarks whose name contains this value, case-insensitive.
    pub filter_name: Option<String>,
    /// Only return benchmarks linked to a model deployment read from this source (`dynamo`, `vllm` or `sglang`).
    pub filter_deployment_source: Option<crate::datadogV2::model::GpuBenchmarkDeploymentSource>,
    /// Only return benchmarks linked to a model deployment named by this tag (`dynamo_graph_deployment`, `app` or `service`).
    pub filter_deployment_tag_key: Option<crate::datadogV2::model::GpuBenchmarkDeploymentTagKey>,
    /// Only return benchmarks linked to a model deployment with this name, the value of its tag.
    pub filter_deployment_name: Option<String>,
    /// Only return benchmarks linked to a model deployment in this env.
    pub filter_deployment_env: Option<String>,
    /// Only return benchmarks linked to a model deployment in this Kubernetes namespace.
    pub filter_deployment_namespace: Option<String>,
    /// Only return benchmarks linked to a model deployment in this datacenter.
    pub filter_deployment_datacenter: Option<String>,
    /// Maximum number of benchmarks to return.
    pub page_limit: Option<i64>,
    /// Number of benchmarks to skip.
    pub page_offset: Option<i64>,
}

impl ListGPUBenchmarksOptionalParams {
    /// Only return benchmarks whose name contains this value, case-insensitive.
    pub fn filter_name(mut self, value: String) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment read from this source (`dynamo`, `vllm` or `sglang`).
    pub fn filter_deployment_source(
        mut self,
        value: crate::datadogV2::model::GpuBenchmarkDeploymentSource,
    ) -> Self {
        self.filter_deployment_source = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment named by this tag (`dynamo_graph_deployment`, `app` or `service`).
    pub fn filter_deployment_tag_key(
        mut self,
        value: crate::datadogV2::model::GpuBenchmarkDeploymentTagKey,
    ) -> Self {
        self.filter_deployment_tag_key = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment with this name, the value of its tag.
    pub fn filter_deployment_name(mut self, value: String) -> Self {
        self.filter_deployment_name = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment in this env.
    pub fn filter_deployment_env(mut self, value: String) -> Self {
        self.filter_deployment_env = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment in this Kubernetes namespace.
    pub fn filter_deployment_namespace(mut self, value: String) -> Self {
        self.filter_deployment_namespace = Some(value);
        self
    }
    /// Only return benchmarks linked to a model deployment in this datacenter.
    pub fn filter_deployment_datacenter(mut self, value: String) -> Self {
        self.filter_deployment_datacenter = Some(value);
        self
    }
    /// Maximum number of benchmarks to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Number of benchmarks to skip.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
}

/// CancelGPUBenchmarkRunError is a struct for typed errors of method [`GPUBenchmarksAPI::cancel_gpu_benchmark_run`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CancelGPUBenchmarkRunError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CancelGPUBenchmarkSweepError is a struct for typed errors of method [`GPUBenchmarksAPI::cancel_gpu_benchmark_sweep`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CancelGPUBenchmarkSweepError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CompareGPUBenchmarkRunError is a struct for typed errors of method [`GPUBenchmarksAPI::compare_gpu_benchmark_run`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompareGPUBenchmarkRunError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CompareGPUBenchmarkSweepError is a struct for typed errors of method [`GPUBenchmarksAPI::compare_gpu_benchmark_sweep`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompareGPUBenchmarkSweepError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CompleteGPUBenchmarkDatasetError is a struct for typed errors of method [`GPUBenchmarksAPI::complete_gpu_benchmark_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompleteGPUBenchmarkDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateGPUBenchmarkError is a struct for typed errors of method [`GPUBenchmarksAPI::create_gpu_benchmark`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateGPUBenchmarkError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateGPUBenchmarkDatasetError is a struct for typed errors of method [`GPUBenchmarksAPI::create_gpu_benchmark_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateGPUBenchmarkDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateGPUBenchmarkRunError is a struct for typed errors of method [`GPUBenchmarksAPI::create_gpu_benchmark_run`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateGPUBenchmarkRunError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateGPUBenchmarkSweepError is a struct for typed errors of method [`GPUBenchmarksAPI::create_gpu_benchmark_sweep`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateGPUBenchmarkSweepError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeclareGPUBenchmarkRunEndpointConfigError is a struct for typed errors of method [`GPUBenchmarksAPI::declare_gpu_benchmark_run_endpoint_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeclareGPUBenchmarkRunEndpointConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteGPUBenchmarkError is a struct for typed errors of method [`GPUBenchmarksAPI::delete_gpu_benchmark`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteGPUBenchmarkError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteGPUBenchmarkDatasetError is a struct for typed errors of method [`GPUBenchmarksAPI::delete_gpu_benchmark_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteGPUBenchmarkDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetGPUBenchmarkError is a struct for typed errors of method [`GPUBenchmarksAPI::get_gpu_benchmark`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGPUBenchmarkError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetGPUBenchmarkDatasetError is a struct for typed errors of method [`GPUBenchmarksAPI::get_gpu_benchmark_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGPUBenchmarkDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetGPUBenchmarkRunError is a struct for typed errors of method [`GPUBenchmarksAPI::get_gpu_benchmark_run`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGPUBenchmarkRunError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetGPUBenchmarkSweepError is a struct for typed errors of method [`GPUBenchmarksAPI::get_gpu_benchmark_sweep`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetGPUBenchmarkSweepError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ImportGPUBenchmarkRunError is a struct for typed errors of method [`GPUBenchmarksAPI::import_gpu_benchmark_run`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ImportGPUBenchmarkRunError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListGPUBenchmarkDatasetsError is a struct for typed errors of method [`GPUBenchmarksAPI::list_gpu_benchmark_datasets`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListGPUBenchmarkDatasetsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListGPUBenchmarkRunsError is a struct for typed errors of method [`GPUBenchmarksAPI::list_gpu_benchmark_runs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListGPUBenchmarkRunsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListGPUBenchmarkSweepsError is a struct for typed errors of method [`GPUBenchmarksAPI::list_gpu_benchmark_sweeps`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListGPUBenchmarkSweepsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListGPUBenchmarksError is a struct for typed errors of method [`GPUBenchmarksAPI::list_gpu_benchmarks`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListGPUBenchmarksError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// TestGPUBenchmarkConnectionError is a struct for typed errors of method [`GPUBenchmarksAPI::test_gpu_benchmark_connection`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TestGPUBenchmarkConnectionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateGPUBenchmarkError is a struct for typed errors of method [`GPUBenchmarksAPI::update_gpu_benchmark`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateGPUBenchmarkError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UploadGPUBenchmarkDatasetPartError is a struct for typed errors of method [`GPUBenchmarksAPI::upload_gpu_benchmark_dataset_part`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UploadGPUBenchmarkDatasetPartError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GPU Benchmarks send load to an OpenAI-compatible inference endpoint and measure how fast it serves your users: time to first token, time per output token, throughput, and errors, at the load you set. Datadog compares each run with previous runs and, when GPU Monitoring identifies them, records the GPUs and inference server behind the endpoint. Benchmarks can also run in your own Kubernetes cluster through its Cluster Agent's Private Action Runner, and can replay datasets of your own traffic.
#[derive(Debug, Clone)]
pub struct GPUBenchmarksAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for GPUBenchmarksAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl GPUBenchmarksAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let reqwest_client_builder = {
            let builder = config.apply_headers(reqwest::Client::builder());
            #[cfg(not(target_arch = "wasm32"))]
            let builder = if let Some(proxy_url) = &config.proxy_url {
                builder.proxy(reqwest::Proxy::all(proxy_url).expect("Failed to parse proxy URL"))
            } else {
                builder
            };
            builder
        };

        let middleware_client_builder = {
            let builder =
                reqwest_middleware::ClientBuilder::new(reqwest_client_builder.build().unwrap());
            #[cfg(feature = "retry")]
            let builder = if config.enable_retry {
                struct RetryableStatus;
                impl reqwest_retry::RetryableStrategy for RetryableStatus {
                    fn handle(
                        &self,
                        res: &Result<reqwest::Response, reqwest_middleware::Error>,
                    ) -> Option<reqwest_retry::Retryable> {
                        match res {
                            Ok(success) => reqwest_retry::default_on_request_success(success),
                            Err(_) => None,
                        }
                    }
                }
                let backoff_policy = reqwest_retry::policies::ExponentialBackoff::builder()
                    .build_with_max_retries(config.max_retries);

                let retry_middleware =
                    reqwest_retry::RetryTransientMiddleware::new_with_policy_and_strategy(
                        backoff_policy,
                        RetryableStatus,
                    );

                builder.with(retry_middleware)
            } else {
                builder
            };
            builder
        };

        let client = middleware_client_builder.build();

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Cancel a GPU inference benchmark run. The run stops asynchronously: its status becomes `cancelled` once traffic has stopped.
    pub async fn cancel_gpu_benchmark_run(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunResponse,
        datadog::Error<CancelGPUBenchmarkRunError>,
    > {
        match self.cancel_gpu_benchmark_run_with_http_info(run_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Cancel a GPU inference benchmark run. The run stops asynchronously: its status becomes `cancelled` once traffic has stopped.
    pub async fn cancel_gpu_benchmark_run_with_http_info(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunResponse>,
        datadog::Error<CancelGPUBenchmarkRunError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.cancel_gpu_benchmark_run";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.cancel_gpu_benchmark_run' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/runs/{run_id}/cancel",
            local_configuration.get_operation_host(local_operation_id),
            run_id = datadog::urlencode(run_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CancelGPUBenchmarkRunError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Cancel a load sweep. The step in progress stops asynchronously; the sweep's status becomes `cancelled` once it has.
    pub async fn cancel_gpu_benchmark_sweep(
        &self,
        sweep_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkSweepResponse,
        datadog::Error<CancelGPUBenchmarkSweepError>,
    > {
        match self
            .cancel_gpu_benchmark_sweep_with_http_info(sweep_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Cancel a load sweep. The step in progress stops asynchronously; the sweep's status becomes `cancelled` once it has.
    pub async fn cancel_gpu_benchmark_sweep_with_http_info(
        &self,
        sweep_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkSweepResponse>,
        datadog::Error<CancelGPUBenchmarkSweepError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.cancel_gpu_benchmark_sweep";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.cancel_gpu_benchmark_sweep' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/sweeps/{sweep_id}/cancel",
            local_configuration.get_operation_host(local_operation_id),
            sweep_id = datadog::urlencode(sweep_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkSweepResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CancelGPUBenchmarkSweepError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Compare a GPU inference benchmark run with another run: the settings that differ, whether they are comparable, the deltas of the headline numbers with noise markers, and a verdict. Without `with`, the run is compared with its benchmark's baseline run, or the previous completed run of the benchmark with the same definition. The other run may belong to another benchmark of the organization, for example a hosted API: their endpoints then differ by design.
    pub async fn compare_gpu_benchmark_run(
        &self,
        run_id: uuid::Uuid,
        params: CompareGPUBenchmarkRunOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunComparisonResponse,
        datadog::Error<CompareGPUBenchmarkRunError>,
    > {
        match self
            .compare_gpu_benchmark_run_with_http_info(run_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Compare a GPU inference benchmark run with another run: the settings that differ, whether they are comparable, the deltas of the headline numbers with noise markers, and a verdict. Without `with`, the run is compared with its benchmark's baseline run, or the previous completed run of the benchmark with the same definition. The other run may belong to another benchmark of the organization, for example a hosted API: their endpoints then differ by design.
    pub async fn compare_gpu_benchmark_run_with_http_info(
        &self,
        run_id: uuid::Uuid,
        params: CompareGPUBenchmarkRunOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunComparisonResponse>,
        datadog::Error<CompareGPUBenchmarkRunError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.compare_gpu_benchmark_run";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.compare_gpu_benchmark_run' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let with = params.with;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/runs/{run_id}/compare",
            local_configuration.get_operation_host(local_operation_id),
            run_id = datadog::urlencode(run_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = with {
            local_req_builder =
                local_req_builder.query(&[("with", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunComparisonResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CompareGPUBenchmarkRunError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Compare each completed step of a GPU inference benchmark sweep with the step of another sweep at the same concurrency. Without `with`, each step is compared with its benchmark's baseline (or the baseline sweep's step at the same concurrency) or its previous completed run.
    pub async fn compare_gpu_benchmark_sweep(
        &self,
        sweep_id: uuid::Uuid,
        params: CompareGPUBenchmarkSweepOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkSweepComparisonResponse,
        datadog::Error<CompareGPUBenchmarkSweepError>,
    > {
        match self
            .compare_gpu_benchmark_sweep_with_http_info(sweep_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Compare each completed step of a GPU inference benchmark sweep with the step of another sweep at the same concurrency. Without `with`, each step is compared with its benchmark's baseline (or the baseline sweep's step at the same concurrency) or its previous completed run.
    pub async fn compare_gpu_benchmark_sweep_with_http_info(
        &self,
        sweep_id: uuid::Uuid,
        params: CompareGPUBenchmarkSweepOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkSweepComparisonResponse>,
        datadog::Error<CompareGPUBenchmarkSweepError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.compare_gpu_benchmark_sweep";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.compare_gpu_benchmark_sweep' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let with = params.with;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/sweeps/{sweep_id}/compare",
            local_configuration.get_operation_host(local_operation_id),
            sweep_id = datadog::urlencode(sweep_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = with {
            local_req_builder =
                local_req_builder.query(&[("with", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkSweepComparisonResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CompareGPUBenchmarkSweepError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Complete a dataset's upload: every part from 1 to `part_count` must be uploaded.
    /// The dataset becomes ready and can no longer change. A dataset in a cluster has nothing
    /// to complete, so the request returns 409 for it.
    pub async fn complete_gpu_benchmark_dataset(
        &self,
        dataset_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkDatasetCompleteRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkDatasetResponse,
        datadog::Error<CompleteGPUBenchmarkDatasetError>,
    > {
        match self
            .complete_gpu_benchmark_dataset_with_http_info(dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Complete a dataset's upload: every part from 1 to `part_count` must be uploaded.
    /// The dataset becomes ready and can no longer change. A dataset in a cluster has nothing
    /// to complete, so the request returns 409 for it.
    pub async fn complete_gpu_benchmark_dataset_with_http_info(
        &self,
        dataset_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkDatasetCompleteRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkDatasetResponse>,
        datadog::Error<CompleteGPUBenchmarkDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.complete_gpu_benchmark_dataset";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.complete_gpu_benchmark_dataset' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets/{dataset_id}/complete",
            local_configuration.get_operation_host(local_operation_id),
            dataset_id = datadog::urlencode(dataset_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CompleteGPUBenchmarkDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a GPU inference benchmark. Runs execute from Datadog against a public endpoint, or, with the `cluster` location, in your Kubernetes cluster against any endpoint it can reach. Header values are write-only: responses only include header names.
    pub async fn create_gpu_benchmark(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkCreateRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkResponse,
        datadog::Error<CreateGPUBenchmarkError>,
    > {
        match self.create_gpu_benchmark_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a GPU inference benchmark. Runs execute from Datadog against a public endpoint, or, with the `cluster` location, in your Kubernetes cluster against any endpoint it can reach. Header values are write-only: responses only include header names.
    pub async fn create_gpu_benchmark_with_http_info(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkResponse>,
        datadog::Error<CreateGPUBenchmarkError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_gpu_benchmark";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_gpu_benchmark' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateGPUBenchmarkError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a dataset, for benchmarks that replay the organization's own traffic (Mooncake
    /// or Weka traces). By default the dataset is uploaded: upload its parts, then complete it.
    /// With a `cluster` location, the dataset stays on a volume of that cluster, which only
    /// benchmarks that run there can replay: it is ready once created and has no parts.
    /// An organization can have at most 20 datasets.
    pub async fn create_gpu_benchmark_dataset(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkDatasetCreateRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkDatasetResponse,
        datadog::Error<CreateGPUBenchmarkDatasetError>,
    > {
        match self.create_gpu_benchmark_dataset_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a dataset, for benchmarks that replay the organization's own traffic (Mooncake
    /// or Weka traces). By default the dataset is uploaded: upload its parts, then complete it.
    /// With a `cluster` location, the dataset stays on a volume of that cluster, which only
    /// benchmarks that run there can replay: it is ready once created and has no parts.
    /// An organization can have at most 20 datasets.
    pub async fn create_gpu_benchmark_dataset_with_http_info(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkDatasetCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkDatasetResponse>,
        datadog::Error<CreateGPUBenchmarkDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_gpu_benchmark_dataset";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_gpu_benchmark_dataset' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateGPUBenchmarkDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Start a run of a GPU inference benchmark on its current definition. The run executes asynchronously: poll it until its status is final. A benchmark runs one run or sweep at a time.
    pub async fn create_gpu_benchmark_run(
        &self,
        benchmark_id: uuid::Uuid,
        params: CreateGPUBenchmarkRunOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunResponse,
        datadog::Error<CreateGPUBenchmarkRunError>,
    > {
        match self
            .create_gpu_benchmark_run_with_http_info(benchmark_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Start a run of a GPU inference benchmark on its current definition. The run executes asynchronously: poll it until its status is final. A benchmark runs one run or sweep at a time.
    pub async fn create_gpu_benchmark_run_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        params: CreateGPUBenchmarkRunOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunResponse>,
        datadog::Error<CreateGPUBenchmarkRunError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_gpu_benchmark_run";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_gpu_benchmark_run' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let idempotency_key = params.idempotency_key;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}/runs",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        if let Some(ref local) = idempotency_key {
            headers.insert(
                "Idempotency-Key",
                local
                    .to_string()
                    .parse()
                    .expect("failed to parse Idempotency-Key header"),
            );
        }

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateGPUBenchmarkRunError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Start a load sweep of a GPU inference benchmark: runs at several concurrency levels, one after another, on the benchmark's current definition and targets. A `search` finds the highest concurrency whose share of requests within the targets reaches `goodput_threshold`, and needs targets; a `curve` runs every level of `concurrency_levels`. A benchmark runs one run or sweep at a time.
    pub async fn create_gpu_benchmark_sweep(
        &self,
        benchmark_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkSweepCreateRequest,
        params: CreateGPUBenchmarkSweepOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkSweepResponse,
        datadog::Error<CreateGPUBenchmarkSweepError>,
    > {
        match self
            .create_gpu_benchmark_sweep_with_http_info(benchmark_id, body, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Start a load sweep of a GPU inference benchmark: runs at several concurrency levels, one after another, on the benchmark's current definition and targets. A `search` finds the highest concurrency whose share of requests within the targets reaches `goodput_threshold`, and needs targets; a `curve` runs every level of `concurrency_levels`. A benchmark runs one run or sweep at a time.
    pub async fn create_gpu_benchmark_sweep_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkSweepCreateRequest,
        params: CreateGPUBenchmarkSweepOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkSweepResponse>,
        datadog::Error<CreateGPUBenchmarkSweepError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_gpu_benchmark_sweep";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_gpu_benchmark_sweep' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let idempotency_key = params.idempotency_key;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}/sweeps",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        if let Some(ref local) = idempotency_key {
            headers.insert(
                "Idempotency-Key",
                local
                    .to_string()
                    .parse()
                    .expect("failed to parse Idempotency-Key header"),
            );
        }

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkSweepResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateGPUBenchmarkSweepError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Declare how a hosted endpoint was configured during a run, for endpoints whose configuration Datadog can't capture from the organization's data, such as a model provider's API. It is stored as the run's `start` deployment configuration, each setting with the declared `source`; sending it again replaces it. Runs of a benchmark linked to a deployment are refused: their configuration is captured.
    pub async fn declare_gpu_benchmark_run_endpoint_config(
        &self,
        run_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkEndpointConfigRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunResponse,
        datadog::Error<DeclareGPUBenchmarkRunEndpointConfigError>,
    > {
        match self
            .declare_gpu_benchmark_run_endpoint_config_with_http_info(run_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Declare how a hosted endpoint was configured during a run, for endpoints whose configuration Datadog can't capture from the organization's data, such as a model provider's API. It is stored as the run's `start` deployment configuration, each setting with the declared `source`; sending it again replaces it. Runs of a benchmark linked to a deployment are refused: their configuration is captured.
    pub async fn declare_gpu_benchmark_run_endpoint_config_with_http_info(
        &self,
        run_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkEndpointConfigRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunResponse>,
        datadog::Error<DeclareGPUBenchmarkRunEndpointConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.declare_gpu_benchmark_run_endpoint_config";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.declare_gpu_benchmark_run_endpoint_config' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/runs/{run_id}/endpoint_config",
            local_configuration.get_operation_host(local_operation_id),
            run_id = datadog::urlencode(run_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<DeclareGPUBenchmarkRunEndpointConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a GPU inference benchmark and its runs. A benchmark with a run in progress cannot be deleted.
    pub async fn delete_gpu_benchmark(
        &self,
        benchmark_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteGPUBenchmarkError>> {
        match self.delete_gpu_benchmark_with_http_info(benchmark_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a GPU inference benchmark and its runs. A benchmark with a run in progress cannot be deleted.
    pub async fn delete_gpu_benchmark_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteGPUBenchmarkError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_gpu_benchmark";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_gpu_benchmark' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteGPUBenchmarkError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a benchmark dataset and its content. A dataset that a benchmark or a run
    /// in progress uses cannot be deleted.
    pub async fn delete_gpu_benchmark_dataset(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteGPUBenchmarkDatasetError>> {
        match self
            .delete_gpu_benchmark_dataset_with_http_info(dataset_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a benchmark dataset and its content. A dataset that a benchmark or a run
    /// in progress uses cannot be deleted.
    pub async fn delete_gpu_benchmark_dataset_with_http_info(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteGPUBenchmarkDatasetError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_gpu_benchmark_dataset";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_gpu_benchmark_dataset' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets/{dataset_id}",
            local_configuration.get_operation_host(local_operation_id),
            dataset_id = datadog::urlencode(dataset_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteGPUBenchmarkDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a GPU inference benchmark.
    pub async fn get_gpu_benchmark(
        &self,
        benchmark_id: uuid::Uuid,
    ) -> Result<crate::datadogV2::model::GpuBenchmarkResponse, datadog::Error<GetGPUBenchmarkError>>
    {
        match self.get_gpu_benchmark_with_http_info(benchmark_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a GPU inference benchmark.
    pub async fn get_gpu_benchmark_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkResponse>,
        datadog::Error<GetGPUBenchmarkError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_gpu_benchmark";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_gpu_benchmark' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetGPUBenchmarkError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a benchmark dataset. Its content is never returned.
    pub async fn get_gpu_benchmark_dataset(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkDatasetResponse,
        datadog::Error<GetGPUBenchmarkDatasetError>,
    > {
        match self
            .get_gpu_benchmark_dataset_with_http_info(dataset_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a benchmark dataset. Its content is never returned.
    pub async fn get_gpu_benchmark_dataset_with_http_info(
        &self,
        dataset_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkDatasetResponse>,
        datadog::Error<GetGPUBenchmarkDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_gpu_benchmark_dataset";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_gpu_benchmark_dataset' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets/{dataset_id}",
            local_configuration.get_operation_host(local_operation_id),
            dataset_id = datadog::urlencode(dataset_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetGPUBenchmarkDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a GPU inference benchmark run, with its results and the deployment's configuration.
    pub async fn get_gpu_benchmark_run(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunResponse,
        datadog::Error<GetGPUBenchmarkRunError>,
    > {
        match self.get_gpu_benchmark_run_with_http_info(run_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a GPU inference benchmark run, with its results and the deployment's configuration.
    pub async fn get_gpu_benchmark_run_with_http_info(
        &self,
        run_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunResponse>,
        datadog::Error<GetGPUBenchmarkRunError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_gpu_benchmark_run";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_gpu_benchmark_run' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/runs/{run_id}",
            local_configuration.get_operation_host(local_operation_id),
            run_id = datadog::urlencode(run_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetGPUBenchmarkRunError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a load sweep with its steps: each step's run, status, results and whether it met the targets.
    pub async fn get_gpu_benchmark_sweep(
        &self,
        sweep_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkSweepResponse,
        datadog::Error<GetGPUBenchmarkSweepError>,
    > {
        match self.get_gpu_benchmark_sweep_with_http_info(sweep_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a load sweep with its steps: each step's run, status, results and whether it met the targets.
    pub async fn get_gpu_benchmark_sweep_with_http_info(
        &self,
        sweep_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkSweepResponse>,
        datadog::Error<GetGPUBenchmarkSweepError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_gpu_benchmark_sweep";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_gpu_benchmark_sweep' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/sweeps/{sweep_id}",
            local_configuration.get_operation_host(local_operation_id),
            sweep_id = datadog::urlencode(sweep_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkSweepResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetGPUBenchmarkSweepError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Import a GPU inference benchmark that you ran yourself with NVIDIA AIPerf 0.13 or later.
    /// Send its summary file, `profile_export_aiperf.json`, as the multipart field `file`. It can be
    /// at most 16 MiB. The run is recorded as `completed` on the benchmark's current definition, with
    /// `source` set to `imported`. Its `created_at` and `finished_at` are the file's `start_time` and
    /// `end_time`. Imported runs have the summary's numbers only: no metrics during the run, request
    /// distributions or captured deployment configuration. When the run settings match, comparing an
    /// imported run with a run that was not imported reports `source_changed`, because they were
    /// measured from different networks.
    ///
    /// AIPerf writes `start_time` and `end_time` in the time zone of the machine that ran it, without an
    /// offset. Send that time zone's offset, like `+02:00`, as the multipart field `utc_offset`, or the
    /// times are read as UTC.
    ///
    /// The file is refused if it is not an AIPerf summary, comes from a cancelled run, has no successful
    /// request, has a negative or out-of-range value, starts before 2025, or ends in the future. An
    /// organization can import the same file only once: importing it again returns 409.
    pub async fn import_gpu_benchmark_run(
        &self,
        benchmark_id: uuid::Uuid,
        params: ImportGPUBenchmarkRunOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunResponse,
        datadog::Error<ImportGPUBenchmarkRunError>,
    > {
        match self
            .import_gpu_benchmark_run_with_http_info(benchmark_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Import a GPU inference benchmark that you ran yourself with NVIDIA AIPerf 0.13 or later.
    /// Send its summary file, `profile_export_aiperf.json`, as the multipart field `file`. It can be
    /// at most 16 MiB. The run is recorded as `completed` on the benchmark's current definition, with
    /// `source` set to `imported`. Its `created_at` and `finished_at` are the file's `start_time` and
    /// `end_time`. Imported runs have the summary's numbers only: no metrics during the run, request
    /// distributions or captured deployment configuration. When the run settings match, comparing an
    /// imported run with a run that was not imported reports `source_changed`, because they were
    /// measured from different networks.
    ///
    /// AIPerf writes `start_time` and `end_time` in the time zone of the machine that ran it, without an
    /// offset. Send that time zone's offset, like `+02:00`, as the multipart field `utc_offset`, or the
    /// times are read as UTC.
    ///
    /// The file is refused if it is not an AIPerf summary, comes from a cancelled run, has no successful
    /// request, has a negative or out-of-range value, starts before 2025, or ends in the future. An
    /// organization can import the same file only once: importing it again returns 409.
    pub async fn import_gpu_benchmark_run_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        params: ImportGPUBenchmarkRunOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunResponse>,
        datadog::Error<ImportGPUBenchmarkRunError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.import_gpu_benchmark_run";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.import_gpu_benchmark_run' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let file = params.file;
        let utc_offset = params.utc_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}/runs/import",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert(
            "Content-Type",
            HeaderValue::from_static("multipart/form-data"),
        );
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ImportGPUBenchmarkRunError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the organization's benchmark datasets, newest first.
    pub async fn list_gpu_benchmark_datasets(
        &self,
        params: ListGPUBenchmarkDatasetsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkDatasetsResponse,
        datadog::Error<ListGPUBenchmarkDatasetsError>,
    > {
        match self
            .list_gpu_benchmark_datasets_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the organization's benchmark datasets, newest first.
    pub async fn list_gpu_benchmark_datasets_with_http_info(
        &self,
        params: ListGPUBenchmarkDatasetsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkDatasetsResponse>,
        datadog::Error<ListGPUBenchmarkDatasetsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_gpu_benchmark_datasets";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_gpu_benchmark_datasets' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkDatasetsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListGPUBenchmarkDatasetsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the runs of a GPU inference benchmark, newest first.
    pub async fn list_gpu_benchmark_runs(
        &self,
        benchmark_id: uuid::Uuid,
        params: ListGPUBenchmarkRunsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkRunsResponse,
        datadog::Error<ListGPUBenchmarkRunsError>,
    > {
        match self
            .list_gpu_benchmark_runs_with_http_info(benchmark_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the runs of a GPU inference benchmark, newest first.
    pub async fn list_gpu_benchmark_runs_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        params: ListGPUBenchmarkRunsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkRunsResponse>,
        datadog::Error<ListGPUBenchmarkRunsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_gpu_benchmark_runs";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_gpu_benchmark_runs' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_sweep_id = params.filter_sweep_id;
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}/runs",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_sweep_id {
            local_req_builder =
                local_req_builder.query(&[("filter[sweep_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkRunsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListGPUBenchmarkRunsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the load sweeps of a GPU inference benchmark, newest first, without their steps.
    pub async fn list_gpu_benchmark_sweeps(
        &self,
        benchmark_id: uuid::Uuid,
        params: ListGPUBenchmarkSweepsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkSweepsResponse,
        datadog::Error<ListGPUBenchmarkSweepsError>,
    > {
        match self
            .list_gpu_benchmark_sweeps_with_http_info(benchmark_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the load sweeps of a GPU inference benchmark, newest first, without their steps.
    pub async fn list_gpu_benchmark_sweeps_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        params: ListGPUBenchmarkSweepsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkSweepsResponse>,
        datadog::Error<ListGPUBenchmarkSweepsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_gpu_benchmark_sweeps";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_gpu_benchmark_sweeps' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}/sweeps",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkSweepsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListGPUBenchmarkSweepsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the GPU inference benchmarks of your organization, most recently updated first.
    pub async fn list_gpu_benchmarks(
        &self,
        params: ListGPUBenchmarksOptionalParams,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarksResponse,
        datadog::Error<ListGPUBenchmarksError>,
    > {
        match self.list_gpu_benchmarks_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the GPU inference benchmarks of your organization, most recently updated first.
    pub async fn list_gpu_benchmarks_with_http_info(
        &self,
        params: ListGPUBenchmarksOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarksResponse>,
        datadog::Error<ListGPUBenchmarksError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_gpu_benchmarks";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_gpu_benchmarks' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_name = params.filter_name;
        let filter_deployment_source = params.filter_deployment_source;
        let filter_deployment_tag_key = params.filter_deployment_tag_key;
        let filter_deployment_name = params.filter_deployment_name;
        let filter_deployment_env = params.filter_deployment_env;
        let filter_deployment_namespace = params.filter_deployment_namespace;
        let filter_deployment_datacenter = params.filter_deployment_datacenter;
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_name {
            local_req_builder =
                local_req_builder.query(&[("filter[name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_deployment_source {
            local_req_builder = local_req_builder
                .query(&[("filter[deployment.source]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_deployment_tag_key {
            local_req_builder = local_req_builder
                .query(&[("filter[deployment.tag_key]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_deployment_name {
            local_req_builder = local_req_builder
                .query(&[("filter[deployment.name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_deployment_env {
            local_req_builder = local_req_builder
                .query(&[("filter[deployment.env]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_deployment_namespace {
            local_req_builder = local_req_builder.query(&[(
                "filter[deployment.namespace]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_deployment_datacenter {
            local_req_builder = local_req_builder.query(&[(
                "filter[deployment.datacenter]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarksResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListGPUBenchmarksError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Send one short chat completion to an endpoint, as a benchmark would define it, and report what came back: status, latency, output tokens and whether `/v1/models` lists the model. A failed request is a 200 with `ok` false. The test is sent from Datadog, whatever the location.
    pub async fn test_gpu_benchmark_connection(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkConnectionTestRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkConnectionTestResponse,
        datadog::Error<TestGPUBenchmarkConnectionError>,
    > {
        match self
            .test_gpu_benchmark_connection_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Send one short chat completion to an endpoint, as a benchmark would define it, and report what came back: status, latency, output tokens and whether `/v1/models` lists the model. A failed request is a 200 with `ok` false. The test is sent from Datadog, whatever the location.
    pub async fn test_gpu_benchmark_connection_with_http_info(
        &self,
        body: crate::datadogV2::model::GpuBenchmarkConnectionTestRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkConnectionTestResponse>,
        datadog::Error<TestGPUBenchmarkConnectionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.test_gpu_benchmark_connection";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.test_gpu_benchmark_connection' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/test-connection",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkConnectionTestResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<TestGPUBenchmarkConnectionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a GPU inference benchmark. Omitted fields are left unchanged. Changing the endpoint, the location or the workload increments `definition_version`.
    pub async fn update_gpu_benchmark(
        &self,
        benchmark_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkResponse,
        datadog::Error<UpdateGPUBenchmarkError>,
    > {
        match self
            .update_gpu_benchmark_with_http_info(benchmark_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update a GPU inference benchmark. Omitted fields are left unchanged. Changing the endpoint, the location or the workload increments `definition_version`.
    pub async fn update_gpu_benchmark_with_http_info(
        &self,
        benchmark_id: uuid::Uuid,
        body: crate::datadogV2::model::GpuBenchmarkUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkResponse>,
        datadog::Error<UpdateGPUBenchmarkError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_gpu_benchmark";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_gpu_benchmark' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/{benchmark_id}",
            local_configuration.get_operation_host(local_operation_id),
            benchmark_id = datadog::urlencode(benchmark_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateGPUBenchmarkError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Upload one part of a dataset whose status is `uploading`, as the multipart field `file`.
    /// The part holds JSONL records, optionally gzipped, and ends with a newline. It can be at most
    /// 64 MiB as sent and 512 MiB decompressed. Datadog checks every record against the dataset's
    /// format. Sending a part again replaces it. A dataset in a cluster has no parts, so the request
    /// returns 409 for it.
    pub async fn upload_gpu_benchmark_dataset_part(
        &self,
        dataset_id: uuid::Uuid,
        part: i64,
        file: Vec<u8>,
    ) -> Result<
        crate::datadogV2::model::GpuBenchmarkDatasetPartResponse,
        datadog::Error<UploadGPUBenchmarkDatasetPartError>,
    > {
        match self
            .upload_gpu_benchmark_dataset_part_with_http_info(dataset_id, part, file)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Upload one part of a dataset whose status is `uploading`, as the multipart field `file`.
    /// The part holds JSONL records, optionally gzipped, and ends with a newline. It can be at most
    /// 64 MiB as sent and 512 MiB decompressed. Datadog checks every record against the dataset's
    /// format. Sending a part again replaces it. A dataset in a cluster has no parts, so the request
    /// returns 409 for it.
    pub async fn upload_gpu_benchmark_dataset_part_with_http_info(
        &self,
        dataset_id: uuid::Uuid,
        part: i64,
        file: Vec<u8>,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GpuBenchmarkDatasetPartResponse>,
        datadog::Error<UploadGPUBenchmarkDatasetPartError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.upload_gpu_benchmark_dataset_part";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.upload_gpu_benchmark_dataset_part' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/gpu/benchmarks/datasets/{dataset_id}/parts/{part}",
            local_configuration.get_operation_host(local_operation_id),
            dataset_id = datadog::urlencode(dataset_id.to_string()),
            part = part
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert(
            "Content-Type",
            HeaderValue::from_static("multipart/form-data"),
        );
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build form parameters
        let mut local_form = form_data_builder::FormData::new(Vec::new());
        let cursor = std::io::Cursor::new(file);
        if let Err(e) = local_form.write_file(
            "file",
            cursor,
            Some("file".as_ref()),
            "application/octet-stream",
        ) {
            return Err(crate::datadog::Error::Io(e));
        };
        headers.insert(
            "Content-Type",
            local_form.content_type_header().parse().unwrap(),
        );
        let form_result = local_form.finish();
        match form_result {
            Ok(form) => local_req_builder = local_req_builder.body(form),
            Err(e) => return Err(crate::datadog::Error::Io(e)),
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GpuBenchmarkDatasetPartResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UploadGPUBenchmarkDatasetPartError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
