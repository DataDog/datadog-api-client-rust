// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a GPU benchmark run. The endpoint, location, workload, deployment, tags and GPUs are the benchmark's when the run started.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkRunAttributes {
    /// ID of the benchmark.
    #[serde(rename = "benchmark_id")]
    pub benchmark_id: uuid::Uuid,
    /// When a cancel of the run was requested.
    #[serde(rename = "cancel_requested_at")]
    pub cancel_requested_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Estimated cost of the GPUs serving the run, at the run's load: every GPU of the
    /// deployment as the run started (or else the benchmark's declared GPUs) counts for the
    /// whole time, and input tokens, CPU, networking, storage and idle time are left out. Set
    /// only when every GPU has a price: the benchmark's `gpu.hour_price_usd`, a Cloud Cost
    /// Management catalog price, or a list price. Computed when the run is read, so price updates
    /// apply to past runs.
    #[serde(rename = "cost")]
    pub cost: Option<crate::datadogV2::model::GpuBenchmarkCost>,
    /// When the run started.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who started the run.
    #[serde(rename = "created_by")]
    pub created_by: String,
    /// Version of the benchmark's run definition the run used.
    #[serde(rename = "definition_version")]
    pub definition_version: i64,
    /// The model deployment behind the endpoint, as GPU Monitoring identifies it. Runs record it, so runs of different benchmarks can be compared by deployment. Not part of the run definition.
    #[serde(rename = "deployment")]
    pub deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment>,
    /// How the run's deployment was configured, read from your Datadog data when the run started and when it ended. A phase is omitted until it is captured. Only returned when getting a single run.
    #[serde(rename = "deployment_config")]
    pub deployment_config: Option<crate::datadogV2::model::GpuBenchmarkDeploymentConfig>,
    /// The OpenAI-compatible chat completions endpoint under test.
    #[serde(rename = "endpoint")]
    pub endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
    /// When the run reached a final status.
    #[serde(rename = "finished_at")]
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The GPUs behind the endpoint, as the benchmark declares them, for endpoints whose
    /// deployment configuration GPU Monitoring can't read, such as a hosted API. Sweep steps
    /// count GPUs from `count` when a run has no captured configuration, and runs are tagged
    /// `gpu_type` with `type`. Not part of the run definition. On update, it replaces the
    /// declared GPUs as a whole, and `{}` clears them.
    #[serde(rename = "gpu")]
    pub gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu>,
    /// When an imported run was imported. Its `created_at` and `finished_at` are when it ran.
    #[serde(rename = "imported_at")]
    pub imported_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Where runs execute. Part of the run definition.
    #[serde(rename = "location")]
    pub location: crate::datadogV2::model::GpuBenchmarkLocation,
    /// The run is stopped if it lasts longer.
    #[serde(rename = "max_duration_seconds")]
    pub max_duration_seconds: i64,
    /// Why the run failed, was invalid or timed out.
    #[serde(rename = "reason")]
    pub reason: Option<String>,
    /// Who ran the run: `datadog` from Datadog's infrastructure, `cluster` in your cluster through its Private Action Runner, or `imported`: run by you and imported from its AIPerf summary.
    #[serde(rename = "source")]
    pub source: Option<crate::datadogV2::model::GpuBenchmarkRunSource>,
    /// Status of a run. `queued`, `applying`, `running` and `collecting` are in progress; `completed`, `cancelled`, `failed`, `invalid` and `timeout` are final.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::GpuBenchmarkRunStatus,
    /// Results of a run, once recorded: latencies in milliseconds, throughput per second.
    #[serde(rename = "summary")]
    pub summary: Option<crate::datadogV2::model::GpuBenchmarkRunSummary>,
    /// ID of the sweep the run is a step of.
    #[serde(rename = "sweep_id")]
    pub sweep_id: Option<uuid::Uuid>,
    /// Tags added to the metrics of the benchmark's runs: at most 20 `key:value` tags, of at
    /// most 200 characters each, with one tag per key. Keys start with a lowercase letter,
    /// followed by lowercase letters, digits, `_`, `-`, `.` or `/`. Keys that runs already
    /// carry are rejected: `run_id`, `benchmark`, `benchmark_id`, `model`, `concurrency`,
    /// `streaming`, `phase`, `sweep_id`, `org_id`, `dynamo_graph_deployment`, `app`,
    /// `service`, `env`, `kube_namespace`, `datacenter`, `inference_source` and `gpu_type`.
    /// Not part of the run definition. On update, they replace the stored tags as a whole, and
    /// `[]` removes them.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Latency targets. A request within all of them counts as a good request. Zero or omitted means no target.
    #[serde(rename = "targets")]
    pub targets: Option<crate::datadogV2::model::GpuBenchmarkTargets>,
    /// Last update time.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// The run compared with its benchmark's baseline or previous run. Only returned with a single run that has results.
    #[serde(rename = "verdict")]
    pub verdict: Option<crate::datadogV2::model::GpuBenchmarkRunVerdict>,
    /// The traffic of a run: synthetic prompts, a scenario, or the organization's own dataset. Part of the run definition. On update, it replaces the stored workload as a whole.
    #[serde(rename = "workload")]
    pub workload: crate::datadogV2::model::GpuBenchmarkWorkload,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkRunAttributes {
    pub fn new(
        benchmark_id: uuid::Uuid,
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: String,
        definition_version: i64,
        endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
        location: crate::datadogV2::model::GpuBenchmarkLocation,
        max_duration_seconds: i64,
        status: crate::datadogV2::model::GpuBenchmarkRunStatus,
        updated_at: chrono::DateTime<chrono::Utc>,
        workload: crate::datadogV2::model::GpuBenchmarkWorkload,
    ) -> GpuBenchmarkRunAttributes {
        GpuBenchmarkRunAttributes {
            benchmark_id,
            cancel_requested_at: None,
            cost: None,
            created_at,
            created_by,
            definition_version,
            deployment: None,
            deployment_config: None,
            endpoint,
            finished_at: None,
            gpu: None,
            imported_at: None,
            location,
            max_duration_seconds,
            reason: None,
            source: None,
            status,
            summary: None,
            sweep_id: None,
            tags: None,
            targets: None,
            updated_at,
            verdict: None,
            workload,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cancel_requested_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.cancel_requested_at = Some(value);
        self
    }

    pub fn cost(mut self, value: crate::datadogV2::model::GpuBenchmarkCost) -> Self {
        self.cost = Some(value);
        self
    }

    pub fn deployment(mut self, value: crate::datadogV2::model::GpuBenchmarkDeployment) -> Self {
        self.deployment = Some(value);
        self
    }

    pub fn deployment_config(
        mut self,
        value: crate::datadogV2::model::GpuBenchmarkDeploymentConfig,
    ) -> Self {
        self.deployment_config = Some(value);
        self
    }

    pub fn finished_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.finished_at = Some(value);
        self
    }

    pub fn gpu(mut self, value: crate::datadogV2::model::GpuBenchmarkGpu) -> Self {
        self.gpu = Some(value);
        self
    }

    pub fn imported_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.imported_at = Some(value);
        self
    }

    pub fn reason(mut self, value: String) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn source(mut self, value: crate::datadogV2::model::GpuBenchmarkRunSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn summary(mut self, value: crate::datadogV2::model::GpuBenchmarkRunSummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn sweep_id(mut self, value: uuid::Uuid) -> Self {
        self.sweep_id = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn targets(mut self, value: crate::datadogV2::model::GpuBenchmarkTargets) -> Self {
        self.targets = Some(value);
        self
    }

    pub fn verdict(mut self, value: crate::datadogV2::model::GpuBenchmarkRunVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkRunAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkRunAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkRunAttributesVisitor {
            type Value = GpuBenchmarkRunAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut benchmark_id: Option<uuid::Uuid> = None;
                let mut cancel_requested_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut cost: Option<crate::datadogV2::model::GpuBenchmarkCost> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut definition_version: Option<i64> = None;
                let mut deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment> = None;
                let mut deployment_config: Option<
                    crate::datadogV2::model::GpuBenchmarkDeploymentConfig,
                > = None;
                let mut endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpoint> = None;
                let mut finished_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu> = None;
                let mut imported_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut location: Option<crate::datadogV2::model::GpuBenchmarkLocation> = None;
                let mut max_duration_seconds: Option<i64> = None;
                let mut reason: Option<String> = None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkRunSource> = None;
                let mut status: Option<crate::datadogV2::model::GpuBenchmarkRunStatus> = None;
                let mut summary: Option<crate::datadogV2::model::GpuBenchmarkRunSummary> = None;
                let mut sweep_id: Option<uuid::Uuid> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut targets: Option<crate::datadogV2::model::GpuBenchmarkTargets> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut verdict: Option<crate::datadogV2::model::GpuBenchmarkRunVerdict> = None;
                let mut workload: Option<crate::datadogV2::model::GpuBenchmarkWorkload> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "benchmark_id" => {
                            benchmark_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cancel_requested_at" => {
                            if v.is_null() {
                                continue;
                            }
                            cancel_requested_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cost" => {
                            if v.is_null() {
                                continue;
                            }
                            cost = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "definition_version" => {
                            definition_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment" => {
                            if v.is_null() {
                                continue;
                            }
                            deployment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment_config" => {
                            if v.is_null() {
                                continue;
                            }
                            deployment_config =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "endpoint" => {
                            endpoint = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "finished_at" => {
                            if v.is_null() {
                                continue;
                            }
                            finished_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpu" => {
                            if v.is_null() {
                                continue;
                            }
                            gpu = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "imported_at" => {
                            if v.is_null() {
                                continue;
                            }
                            imported_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "location" => {
                            location = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_duration_seconds" => {
                            max_duration_seconds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            if v.is_null() {
                                continue;
                            }
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            if v.is_null() {
                                continue;
                            }
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::GpuBenchmarkRunSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::GpuBenchmarkRunStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "summary" => {
                            if v.is_null() {
                                continue;
                            }
                            summary = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sweep_id" => {
                            if v.is_null() {
                                continue;
                            }
                            sweep_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "targets" => {
                            if v.is_null() {
                                continue;
                            }
                            targets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "verdict" => {
                            if v.is_null() {
                                continue;
                            }
                            verdict = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "workload" => {
                            workload = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let benchmark_id =
                    benchmark_id.ok_or_else(|| M::Error::missing_field("benchmark_id"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let definition_version = definition_version
                    .ok_or_else(|| M::Error::missing_field("definition_version"))?;
                let endpoint = endpoint.ok_or_else(|| M::Error::missing_field("endpoint"))?;
                let location = location.ok_or_else(|| M::Error::missing_field("location"))?;
                let max_duration_seconds = max_duration_seconds
                    .ok_or_else(|| M::Error::missing_field("max_duration_seconds"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let workload = workload.ok_or_else(|| M::Error::missing_field("workload"))?;

                let content = GpuBenchmarkRunAttributes {
                    benchmark_id,
                    cancel_requested_at,
                    cost,
                    created_at,
                    created_by,
                    definition_version,
                    deployment,
                    deployment_config,
                    endpoint,
                    finished_at,
                    gpu,
                    imported_at,
                    location,
                    max_duration_seconds,
                    reason,
                    source,
                    status,
                    summary,
                    sweep_id,
                    tags,
                    targets,
                    updated_at,
                    verdict,
                    workload,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkRunAttributesVisitor)
    }
}
