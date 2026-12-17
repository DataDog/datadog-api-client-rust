// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The run compared with its benchmark's baseline or previous run. Only returned with a single run that has results.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkRunVerdict {
    /// Whether two runs measure the same thing. `settings_changed`: a field of the run definition differs; across benchmarks, only the workload and the request body count. `source_changed`: the settings match, but only one of the runs was imported, so they were measured from different networks.
    #[serde(rename = "comparability")]
    pub comparability: crate::datadogV2::model::GpuBenchmarkComparability,
    /// The run compared with.
    #[serde(rename = "compared_with_run_id")]
    pub compared_with_run_id: uuid::Uuid,
    /// Whether the run compared with belongs to another benchmark.
    #[serde(rename = "cross_benchmark")]
    pub cross_benchmark: bool,
    /// Deltas of the headline numbers.
    #[serde(rename = "metrics")]
    pub metrics: Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>,
    /// Why the verdict is not_comparable, or the metrics behind it.
    #[serde(rename = "reason")]
    pub reason: Option<String>,
    /// How the run compared with was picked: `requested` with `with`, the benchmark's pinned `baseline`, or the `previous` completed run with the same definition.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::GpuBenchmarkComparisonSource,
    /// A run against the run it is compared with: a `regression` if a headline number got significantly worse, an `improvement` if at least one got better and none worse, `neutral` if all are within noise, `not_comparable` if a run has no results or the settings differ.
    #[serde(rename = "verdict")]
    pub verdict: crate::datadogV2::model::GpuBenchmarkVerdict,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkRunVerdict {
    pub fn new(
        comparability: crate::datadogV2::model::GpuBenchmarkComparability,
        compared_with_run_id: uuid::Uuid,
        cross_benchmark: bool,
        metrics: Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>,
        source: crate::datadogV2::model::GpuBenchmarkComparisonSource,
        verdict: crate::datadogV2::model::GpuBenchmarkVerdict,
    ) -> GpuBenchmarkRunVerdict {
        GpuBenchmarkRunVerdict {
            comparability,
            compared_with_run_id,
            cross_benchmark,
            metrics,
            reason: None,
            source,
            verdict,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn reason(mut self, value: String) -> Self {
        self.reason = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkRunVerdict {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkRunVerdictVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkRunVerdictVisitor {
            type Value = GpuBenchmarkRunVerdict;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut comparability: Option<crate::datadogV2::model::GpuBenchmarkComparability> =
                    None;
                let mut compared_with_run_id: Option<uuid::Uuid> = None;
                let mut cross_benchmark: Option<bool> = None;
                let mut metrics: Option<Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>> =
                    None;
                let mut reason: Option<String> = None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkComparisonSource> =
                    None;
                let mut verdict: Option<crate::datadogV2::model::GpuBenchmarkVerdict> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "comparability" => {
                            comparability =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _comparability) = comparability {
                                match _comparability {
                                    crate::datadogV2::model::GpuBenchmarkComparability::UnparsedObject(_comparability) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "compared_with_run_id" => {
                            compared_with_run_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cross_benchmark" => {
                            cross_benchmark =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metrics" => {
                            metrics = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            if v.is_null() {
                                continue;
                            }
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::GpuBenchmarkComparisonSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "verdict" => {
                            verdict = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _verdict) = verdict {
                                match _verdict {
                                    crate::datadogV2::model::GpuBenchmarkVerdict::UnparsedObject(_verdict) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let comparability =
                    comparability.ok_or_else(|| M::Error::missing_field("comparability"))?;
                let compared_with_run_id = compared_with_run_id
                    .ok_or_else(|| M::Error::missing_field("compared_with_run_id"))?;
                let cross_benchmark =
                    cross_benchmark.ok_or_else(|| M::Error::missing_field("cross_benchmark"))?;
                let metrics = metrics.ok_or_else(|| M::Error::missing_field("metrics"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let verdict = verdict.ok_or_else(|| M::Error::missing_field("verdict"))?;

                let content = GpuBenchmarkRunVerdict {
                    comparability,
                    compared_with_run_id,
                    cross_benchmark,
                    metrics,
                    reason,
                    source,
                    verdict,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkRunVerdictVisitor)
    }
}
