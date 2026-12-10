// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a GPU benchmark to create.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkCreateAttributes {
    /// The model deployment behind the endpoint, as GPU Monitoring identifies it. Runs record it, so runs of different benchmarks can be compared by deployment. Not part of the run definition.
    #[serde(rename = "deployment")]
    pub deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment>,
    /// The OpenAI-compatible chat completions endpoint to benchmark.
    #[serde(rename = "endpoint")]
    pub endpoint: crate::datadogV2::model::GpuBenchmarkEndpointInput,
    /// The GPUs behind the endpoint, as the benchmark declares them, for endpoints whose
    /// deployment configuration GPU Monitoring can't read, such as a hosted API. Sweep steps
    /// count GPUs from `count` when a run has no captured configuration, and runs are tagged
    /// `gpu_type` with `type`. Not part of the run definition. On update, it replaces the
    /// declared GPUs as a whole, and `{}` clears them.
    #[serde(rename = "gpu")]
    pub gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu>,
    /// Where runs execute. Part of the run definition.
    #[serde(rename = "location")]
    pub location: Option<crate::datadogV2::model::GpuBenchmarkLocation>,
    /// A run that lasts longer is stopped: 60 to 86400 seconds (24 hours), or for a scenario, at least its duration plus 3600 seconds of setup. Defaults to 600, or to a scenario's minimum.
    #[serde(rename = "max_duration_seconds")]
    pub max_duration_seconds: Option<i64>,
    /// Name of the benchmark.
    #[serde(rename = "name")]
    pub name: String,
    /// Sets the benchmark's schedule, as the caller. On update, it replaces the schedule as a
    /// whole, and `{}` removes it.
    #[serde(rename = "schedule")]
    pub schedule: Option<crate::datadogV2::model::GpuBenchmarkScheduleInput>,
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
    /// The traffic of a run: synthetic prompts, a scenario, or the organization's own dataset. Part of the run definition. On update, it replaces the stored workload as a whole.
    #[serde(rename = "workload")]
    pub workload: Option<crate::datadogV2::model::GpuBenchmarkWorkload>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkCreateAttributes {
    pub fn new(
        endpoint: crate::datadogV2::model::GpuBenchmarkEndpointInput,
        name: String,
    ) -> GpuBenchmarkCreateAttributes {
        GpuBenchmarkCreateAttributes {
            deployment: None,
            endpoint,
            gpu: None,
            location: None,
            max_duration_seconds: None,
            name,
            schedule: None,
            tags: None,
            targets: None,
            workload: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn deployment(mut self, value: crate::datadogV2::model::GpuBenchmarkDeployment) -> Self {
        self.deployment = Some(value);
        self
    }

    pub fn gpu(mut self, value: crate::datadogV2::model::GpuBenchmarkGpu) -> Self {
        self.gpu = Some(value);
        self
    }

    pub fn location(mut self, value: crate::datadogV2::model::GpuBenchmarkLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn max_duration_seconds(mut self, value: i64) -> Self {
        self.max_duration_seconds = Some(value);
        self
    }

    pub fn schedule(mut self, value: crate::datadogV2::model::GpuBenchmarkScheduleInput) -> Self {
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

    pub fn workload(mut self, value: crate::datadogV2::model::GpuBenchmarkWorkload) -> Self {
        self.workload = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkCreateAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkCreateAttributesVisitor {
            type Value = GpuBenchmarkCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut deployment: Option<crate::datadogV2::model::GpuBenchmarkDeployment> = None;
                let mut endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpointInput> = None;
                let mut gpu: Option<crate::datadogV2::model::GpuBenchmarkGpu> = None;
                let mut location: Option<crate::datadogV2::model::GpuBenchmarkLocation> = None;
                let mut max_duration_seconds: Option<i64> = None;
                let mut name: Option<String> = None;
                let mut schedule: Option<crate::datadogV2::model::GpuBenchmarkScheduleInput> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut targets: Option<crate::datadogV2::model::GpuBenchmarkTargets> = None;
                let mut workload: Option<crate::datadogV2::model::GpuBenchmarkWorkload> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                            if v.is_null() {
                                continue;
                            }
                            location = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_duration_seconds" => {
                            if v.is_null() {
                                continue;
                            }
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
                        "workload" => {
                            if v.is_null() {
                                continue;
                            }
                            workload = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let endpoint = endpoint.ok_or_else(|| M::Error::missing_field("endpoint"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = GpuBenchmarkCreateAttributes {
                    deployment,
                    endpoint,
                    gpu,
                    location,
                    max_duration_seconds,
                    name,
                    schedule,
                    tags,
                    targets,
                    workload,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkCreateAttributesVisitor)
    }
}
