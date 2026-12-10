// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a GPU benchmark.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkAttributes {
    /// The run this benchmark's runs are compared with by default: a completed run of the organization, possibly of another benchmark. Not part of the run definition.
    #[serde(rename = "baseline_run_id")]
    pub baseline_run_id: Option<uuid::Uuid>,
    /// Creation time.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who created the benchmark.
    #[serde(rename = "created_by")]
    pub created_by: String,
    /// Version of the run definition: the endpoint, the location and the workload. It increments when one of them changes.
    #[serde(rename = "definition_version")]
    pub definition_version: i64,
    /// The model deployment behind the endpoint, as GPU Monitoring identifies it. Runs record it, so runs of different benchmarks can be compared by deployment. Not part of the run definition.
    #[serde(rename = "deployment")]
    pub deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment>,
    /// The OpenAI-compatible chat completions endpoint under test.
    #[serde(rename = "endpoint")]
    pub endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
    /// The GPUs behind the endpoint, as the benchmark declares them, for endpoints whose
    /// deployment configuration GPU Monitoring can't read, such as a hosted API. Sweep steps
    /// count GPUs from `count` when a run has no captured configuration, and runs are tagged
    /// `gpu_type` with `type`. Not part of the run definition. On update, it replaces the
    /// declared GPUs as a whole, and `{}` clears them.
    #[serde(rename = "gpu")]
    pub gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu>,
    /// Where runs execute. Part of the run definition.
    #[serde(rename = "location")]
    pub location: crate::datadogV2::model::GpuBenchmarkLocation,
    /// A run that lasts longer is stopped. Not part of the run definition.
    #[serde(rename = "max_duration_seconds")]
    pub max_duration_seconds: i64,
    /// Name of the benchmark.
    #[serde(rename = "name")]
    pub name: String,
    /// Starts a run of the benchmark on a cron, evaluated in UTC, at most once an hour. Runs
    /// start within a few minutes of each firing, as the user who last set the schedule, and a
    /// firing is skipped while the benchmark already has an active run or sweep. Not part of
    /// the run definition.
    #[serde(rename = "schedule")]
    pub schedule: Option<crate::datadogV2::model::GpuBenchmarkSchedule>,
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
    /// The traffic of a run: synthetic prompts, a scenario, or the organization's own dataset. Part of the run definition. On update, it replaces the stored workload as a whole.
    #[serde(rename = "workload")]
    pub workload: crate::datadogV2::model::GpuBenchmarkWorkload,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: String,
        definition_version: i64,
        endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
        location: crate::datadogV2::model::GpuBenchmarkLocation,
        max_duration_seconds: i64,
        name: String,
        updated_at: chrono::DateTime<chrono::Utc>,
        workload: crate::datadogV2::model::GpuBenchmarkWorkload,
    ) -> GpuBenchmarkAttributes {
        GpuBenchmarkAttributes {
            baseline_run_id: None,
            created_at,
            created_by,
            definition_version,
            deployment: None,
            endpoint,
            gpu: None,
            location,
            max_duration_seconds,
            name,
            schedule: None,
            tags: None,
            targets: None,
            updated_at,
            workload,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn baseline_run_id(mut self, value: uuid::Uuid) -> Self {
        self.baseline_run_id = Some(value);
        self
    }

    pub fn deployment(mut self, value: crate::datadogV2::model::GpuBenchmarkDeployment) -> Self {
        self.deployment = Some(value);
        self
    }

    pub fn gpu(mut self, value: crate::datadogV2::model::GpuBenchmarkGpu) -> Self {
        self.gpu = Some(value);
        self
    }

    pub fn schedule(mut self, value: crate::datadogV2::model::GpuBenchmarkSchedule) -> Self {
        self.schedule = Some(value);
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

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkAttributesVisitor {
            type Value = GpuBenchmarkAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut baseline_run_id: Option<uuid::Uuid> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut definition_version: Option<i64> = None;
                let mut deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment> = None;
                let mut endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpoint> = None;
                let mut gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu> = None;
                let mut location: Option<crate::datadogV2::model::GpuBenchmarkLocation> = None;
                let mut max_duration_seconds: Option<i64> = None;
                let mut name: Option<String> = None;
                let mut schedule: Option<crate::datadogV2::model::GpuBenchmarkSchedule> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut targets: Option<crate::datadogV2::model::GpuBenchmarkTargets> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut workload: Option<crate::datadogV2::model::GpuBenchmarkWorkload> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "baseline_run_id" => {
                            if v.is_null() {
                                continue;
                            }
                            baseline_run_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "endpoint" => {
                            endpoint = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpu" => {
                            if v.is_null() {
                                continue;
                            }
                            gpu = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "location" => {
                            location = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_duration_seconds" => {
                            max_duration_seconds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "schedule" => {
                            if v.is_null() {
                                continue;
                            }
                            schedule = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let definition_version = definition_version
                    .ok_or_else(|| M::Error::missing_field("definition_version"))?;
                let endpoint = endpoint.ok_or_else(|| M::Error::missing_field("endpoint"))?;
                let location = location.ok_or_else(|| M::Error::missing_field("location"))?;
                let max_duration_seconds = max_duration_seconds
                    .ok_or_else(|| M::Error::missing_field("max_duration_seconds"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let workload = workload.ok_or_else(|| M::Error::missing_field("workload"))?;

                let content = GpuBenchmarkAttributes {
                    baseline_run_id,
                    created_at,
                    created_by,
                    definition_version,
                    deployment,
                    endpoint,
                    gpu,
                    location,
                    max_duration_seconds,
                    name,
                    schedule,
                    tags,
                    targets,
                    updated_at,
                    workload,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkAttributesVisitor)
    }
}
