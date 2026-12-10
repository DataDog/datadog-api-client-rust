// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a load sweep. The targets are the benchmark's when the sweep started.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepAttributes {
    /// ID of the benchmark.
    #[serde(rename = "benchmark_id")]
    pub benchmark_id: uuid::Uuid,
    /// When a cancel of the sweep was requested.
    #[serde(rename = "cancel_requested_at")]
    pub cancel_requested_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Concurrency levels, ascending and without repeats.
    #[serde(rename = "concurrency_levels")]
    pub concurrency_levels: Option<Vec<i64>>,
    /// When the sweep started.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who started the sweep.
    #[serde(rename = "created_by")]
    pub created_by: String,
    /// Version of the benchmark's run definition the sweep used.
    #[serde(rename = "definition_version")]
    pub definition_version: i64,
    /// When the sweep reached a final status.
    #[serde(rename = "finished_at")]
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Share of requests within the targets a step needs to pass.
    #[serde(rename = "goodput_threshold")]
    pub goodput_threshold: f64,
    /// Kind of sweep. `search` finds the highest concurrency whose share of requests within the targets reaches `goodput_threshold`, and needs targets; `curve` runs every concurrency in `concurrency_levels`.
    #[serde(rename = "kind")]
    pub kind: crate::datadogV2::model::GpuBenchmarkSweepKind,
    /// Highest concurrency of a search.
    #[serde(rename = "max_concurrency")]
    pub max_concurrency: Option<i64>,
    /// Lowest concurrency of a search.
    #[serde(rename = "min_concurrency")]
    pub min_concurrency: Option<i64>,
    /// Why the sweep failed.
    #[serde(rename = "reason")]
    pub reason: Option<String>,
    /// The highest concurrency within the targets.
    #[serde(rename = "result")]
    pub result: Option<crate::datadogV2::model::GpuBenchmarkSweepResult>,
    /// Status of a sweep.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::GpuBenchmarkSweepStatus,
    /// Steps of the sweep. Only returned when getting a single sweep.
    #[serde(rename = "steps")]
    pub steps: Option<Vec<crate::datadogV2::model::GpuBenchmarkSweepStep>>,
    /// Latency targets. A request within all of them counts as a good request. Zero or omitted means no target.
    #[serde(rename = "targets")]
    pub targets: Option<crate::datadogV2::model::GpuBenchmarkTargets>,
    /// Last update time.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepAttributes {
    pub fn new(
        benchmark_id: uuid::Uuid,
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: String,
        definition_version: i64,
        goodput_threshold: f64,
        kind: crate::datadogV2::model::GpuBenchmarkSweepKind,
        status: crate::datadogV2::model::GpuBenchmarkSweepStatus,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> GpuBenchmarkSweepAttributes {
        GpuBenchmarkSweepAttributes {
            benchmark_id,
            cancel_requested_at: None,
            concurrency_levels: None,
            created_at,
            created_by,
            definition_version,
            finished_at: None,
            goodput_threshold,
            kind,
            max_concurrency: None,
            min_concurrency: None,
            reason: None,
            result: None,
            status,
            steps: None,
            targets: None,
            updated_at,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cancel_requested_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.cancel_requested_at = Some(value);
        self
    }

    pub fn concurrency_levels(mut self, value: Vec<i64>) -> Self {
        self.concurrency_levels = Some(value);
        self
    }

    pub fn finished_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.finished_at = Some(value);
        self
    }

    pub fn max_concurrency(mut self, value: i64) -> Self {
        self.max_concurrency = Some(value);
        self
    }

    pub fn min_concurrency(mut self, value: i64) -> Self {
        self.min_concurrency = Some(value);
        self
    }

    pub fn reason(mut self, value: String) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn result(mut self, value: crate::datadogV2::model::GpuBenchmarkSweepResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<crate::datadogV2::model::GpuBenchmarkSweepStep>) -> Self {
        self.steps = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepAttributesVisitor {
            type Value = GpuBenchmarkSweepAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut benchmark_id: Option<uuid::Uuid> = None;
                let mut cancel_requested_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut concurrency_levels: Option<Vec<i64>> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut definition_version: Option<i64> = None;
                let mut finished_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut goodput_threshold: Option<f64> = None;
                let mut kind: Option<crate::datadogV2::model::GpuBenchmarkSweepKind> = None;
                let mut max_concurrency: Option<i64> = None;
                let mut min_concurrency: Option<i64> = None;
                let mut reason: Option<String> = None;
                let mut result: Option<crate::datadogV2::model::GpuBenchmarkSweepResult> = None;
                let mut status: Option<crate::datadogV2::model::GpuBenchmarkSweepStatus> = None;
                let mut steps: Option<Vec<crate::datadogV2::model::GpuBenchmarkSweepStep>> = None;
                let mut targets: Option<crate::datadogV2::model::GpuBenchmarkTargets> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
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
                        "concurrency_levels" => {
                            if v.is_null() {
                                continue;
                            }
                            concurrency_levels =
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
                        "finished_at" => {
                            if v.is_null() {
                                continue;
                            }
                            finished_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "goodput_threshold" => {
                            goodput_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV2::model::GpuBenchmarkSweepKind::UnparsedObject(_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "max_concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            max_concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            min_concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            if v.is_null() {
                                continue;
                            }
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "result" => {
                            if v.is_null() {
                                continue;
                            }
                            result = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::GpuBenchmarkSweepStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "steps" => {
                            if v.is_null() {
                                continue;
                            }
                            steps = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let goodput_threshold = goodput_threshold
                    .ok_or_else(|| M::Error::missing_field("goodput_threshold"))?;
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = GpuBenchmarkSweepAttributes {
                    benchmark_id,
                    cancel_requested_at,
                    concurrency_levels,
                    created_at,
                    created_by,
                    definition_version,
                    finished_at,
                    goodput_threshold,
                    kind,
                    max_concurrency,
                    min_concurrency,
                    reason,
                    result,
                    status,
                    steps,
                    targets,
                    updated_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepAttributesVisitor)
    }
}
