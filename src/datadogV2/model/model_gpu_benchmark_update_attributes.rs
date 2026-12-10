// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Changes to a GPU benchmark. Omitted fields are left unchanged; `targets: {}` clears the targets, `deployment: {}` removes the link to a deployment, `tags: []` removes the tags and `gpu: {}` clears the declared GPUs.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkUpdateAttributes {
    /// Pin a completed run of the organization, possibly of another benchmark, as the baseline. An empty string unpins it.
    #[serde(rename = "baseline_run_id")]
    pub baseline_run_id: Option<String>,
    /// The model deployment to link the benchmark to, replaced whole. `{}` removes the link. Otherwise `source`, `tag_key` and `name` are required, as on creation.
    #[serde(rename = "deployment")]
    pub deployment: Option<crate::datadogV2::model::GpuBenchmarkDeploymentUpdate>,
    /// Changes to the endpoint. Omitted fields are left unchanged; `extra_body: {}` removes the extra body and `server_metrics_urls: []` removes the server metrics URLs.
    #[serde(rename = "endpoint")]
    pub endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpointUpdate>,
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
    /// A run that lasts longer is stopped.
    #[serde(rename = "max_duration_seconds")]
    pub max_duration_seconds: Option<i64>,
    /// Name of the benchmark.
    #[serde(rename = "name")]
    pub name: Option<String>,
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

impl GpuBenchmarkUpdateAttributes {
    pub fn new() -> GpuBenchmarkUpdateAttributes {
        GpuBenchmarkUpdateAttributes {
            baseline_run_id: None,
            deployment: None,
            endpoint: None,
            gpu: None,
            location: None,
            max_duration_seconds: None,
            name: None,
            schedule: None,
            tags: None,
            targets: None,
            workload: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn baseline_run_id(mut self, value: String) -> Self {
        self.baseline_run_id = Some(value);
        self
    }

    pub fn deployment(
        mut self,
        value: crate::datadogV2::model::GpuBenchmarkDeploymentUpdate,
    ) -> Self {
        self.deployment = Some(value);
        self
    }

    pub fn endpoint(mut self, value: crate::datadogV2::model::GpuBenchmarkEndpointUpdate) -> Self {
        self.endpoint = Some(value);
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

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl Default for GpuBenchmarkUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkUpdateAttributesVisitor {
            type Value = GpuBenchmarkUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut baseline_run_id: Option<String> = None;
                let mut deployment: Option<crate::datadogV2::model::GpuBenchmarkDeploymentUpdate> =
                    None;
                let mut endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpointUpdate> =
                    None;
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
                        "baseline_run_id" => {
                            if v.is_null() {
                                continue;
                            }
                            baseline_run_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment" => {
                            if v.is_null() {
                                continue;
                            }
                            deployment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "endpoint" => {
                            if v.is_null() {
                                continue;
                            }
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
                            if v.is_null() {
                                continue;
                            }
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

                let content = GpuBenchmarkUpdateAttributes {
                    baseline_run_id,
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

        deserializer.deserialize_any(GpuBenchmarkUpdateAttributesVisitor)
    }
}
