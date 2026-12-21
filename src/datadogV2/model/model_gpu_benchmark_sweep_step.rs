// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// One run of a sweep.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepStep {
    /// Concurrency of the step.
    #[serde(rename = "concurrency")]
    pub concurrency: i64,
    /// Estimated cost of the GPUs serving the run, at the run's load: every GPU of the
    /// deployment as the run started (or else the benchmark's declared GPUs) counts for the
    /// whole time, and input tokens, CPU, networking, storage and idle time are left out. Set
    /// only when every GPU has a price: the benchmark's `gpu.hour_price_usd`, a Cloud Cost
    /// Management catalog price, or a list price. Computed when the run is read, so price updates
    /// apply to past runs.
    #[serde(rename = "cost")]
    pub cost: Option<crate::datadogV2::model::GpuBenchmarkCost>,
    /// Number of GPUs of the deployment when the run started, from its configuration, or else from the benchmark's declared `gpu.count` when the run has no captured configuration.
    #[serde(rename = "gpu_count")]
    pub gpu_count: Option<i64>,
    /// Whether the step met the targets. Omitted until the run has a result, and on a sweep without targets.
    #[serde(rename = "passed")]
    pub passed: Option<bool>,
    /// ID of the step's run.
    #[serde(rename = "run_id")]
    pub run_id: uuid::Uuid,
    /// Status of a run. `queued`, `applying`, `running` and `collecting` are in progress; `completed`, `cancelled`, `failed`, `invalid` and `timeout` are final.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::GpuBenchmarkRunStatus,
    /// Results of a run, once recorded: latencies in milliseconds, throughput per second.
    #[serde(rename = "summary")]
    pub summary: Option<crate::datadogV2::model::GpuBenchmarkRunSummary>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepStep {
    pub fn new(
        concurrency: i64,
        run_id: uuid::Uuid,
        status: crate::datadogV2::model::GpuBenchmarkRunStatus,
    ) -> GpuBenchmarkSweepStep {
        GpuBenchmarkSweepStep {
            concurrency,
            cost: None,
            gpu_count: None,
            passed: None,
            run_id,
            status,
            summary: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cost(mut self, value: crate::datadogV2::model::GpuBenchmarkCost) -> Self {
        self.cost = Some(value);
        self
    }

    pub fn gpu_count(mut self, value: i64) -> Self {
        self.gpu_count = Some(value);
        self
    }

    pub fn passed(mut self, value: bool) -> Self {
        self.passed = Some(value);
        self
    }

    pub fn summary(mut self, value: crate::datadogV2::model::GpuBenchmarkRunSummary) -> Self {
        self.summary = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepStep {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepStepVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepStepVisitor {
            type Value = GpuBenchmarkSweepStep;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut concurrency: Option<i64> = None;
                let mut cost: Option<crate::datadogV2::model::GpuBenchmarkCost> = None;
                let mut gpu_count: Option<i64> = None;
                let mut passed: Option<bool> = None;
                let mut run_id: Option<uuid::Uuid> = None;
                let mut status: Option<crate::datadogV2::model::GpuBenchmarkRunStatus> = None;
                let mut summary: Option<crate::datadogV2::model::GpuBenchmarkRunSummary> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "concurrency" => {
                            concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cost" => {
                            if v.is_null() {
                                continue;
                            }
                            cost = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpu_count" => {
                            if v.is_null() {
                                continue;
                            }
                            gpu_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "passed" => {
                            if v.is_null() {
                                continue;
                            }
                            passed = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "run_id" => {
                            run_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let concurrency =
                    concurrency.ok_or_else(|| M::Error::missing_field("concurrency"))?;
                let run_id = run_id.ok_or_else(|| M::Error::missing_field("run_id"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = GpuBenchmarkSweepStep {
                    concurrency,
                    cost,
                    gpu_count,
                    passed,
                    run_id,
                    status,
                    summary,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepStepVisitor)
    }
}
