// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A step of a sweep compared with another run at the same concurrency.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepComparisonStep {
    /// Whether two runs measure the same thing. `settings_changed`: a field of the run definition differs; across benchmarks, only the workload and the request body count. `source_changed`: the settings match, but only one of the runs was imported, so they were measured from different networks.
    #[serde(rename = "comparability")]
    pub comparability: crate::datadogV2::model::GpuBenchmarkComparability,
    /// The step's concurrency.
    #[serde(rename = "concurrency")]
    pub concurrency: i64,
    /// Whether the runs belong to different benchmarks.
    #[serde(rename = "cross_benchmark")]
    pub cross_benchmark: bool,
    /// The settings of the deployments' start captures that differ, matching groups by role. Null when either run has no capture. They never make the runs not comparable.
    #[serde(
        rename = "deployment_settings",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub deployment_settings:
        Option<Option<Vec<crate::datadogV2::model::GpuBenchmarkDeploymentSettingDiff>>>,
    /// Deltas of the headline numbers.
    #[serde(rename = "metrics")]
    pub metrics: Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>,
    /// The step's run.
    #[serde(rename = "run_id")]
    pub run_id: uuid::Uuid,
    /// The fields of the run definition that differ.
    #[serde(rename = "settings")]
    pub settings: Vec<crate::datadogV2::model::GpuBenchmarkSettingDiff>,
    /// How the run compared with was picked: `requested` with `with`, the benchmark's pinned `baseline`, or the `previous` completed run with the same definition.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::GpuBenchmarkComparisonSource,
    /// A run against the run it is compared with: a `regression` if a headline number got significantly worse, an `improvement` if at least one got better and none worse, `neutral` if all are within noise, `not_comparable` if a run has no results or the settings differ.
    #[serde(rename = "verdict")]
    pub verdict: crate::datadogV2::model::GpuBenchmarkVerdict,
    /// Why the verdict is not_comparable, or the metrics behind it.
    #[serde(rename = "verdict_reason")]
    pub verdict_reason: Option<String>,
    /// The run compared with.
    #[serde(rename = "with_run_id")]
    pub with_run_id: uuid::Uuid,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepComparisonStep {
    pub fn new(
        comparability: crate::datadogV2::model::GpuBenchmarkComparability,
        concurrency: i64,
        cross_benchmark: bool,
        metrics: Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>,
        run_id: uuid::Uuid,
        settings: Vec<crate::datadogV2::model::GpuBenchmarkSettingDiff>,
        source: crate::datadogV2::model::GpuBenchmarkComparisonSource,
        verdict: crate::datadogV2::model::GpuBenchmarkVerdict,
        with_run_id: uuid::Uuid,
    ) -> GpuBenchmarkSweepComparisonStep {
        GpuBenchmarkSweepComparisonStep {
            comparability,
            concurrency,
            cross_benchmark,
            deployment_settings: None,
            metrics,
            run_id,
            settings,
            source,
            verdict,
            verdict_reason: None,
            with_run_id,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn deployment_settings(
        mut self,
        value: Option<Vec<crate::datadogV2::model::GpuBenchmarkDeploymentSettingDiff>>,
    ) -> Self {
        self.deployment_settings = Some(value);
        self
    }

    pub fn verdict_reason(mut self, value: String) -> Self {
        self.verdict_reason = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepComparisonStep {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepComparisonStepVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepComparisonStepVisitor {
            type Value = GpuBenchmarkSweepComparisonStep;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut comparability: Option<crate::datadogV2::model::GpuBenchmarkComparability> =
                    None;
                let mut concurrency: Option<i64> = None;
                let mut cross_benchmark: Option<bool> = None;
                let mut deployment_settings: Option<
                    Option<Vec<crate::datadogV2::model::GpuBenchmarkDeploymentSettingDiff>>,
                > = None;
                let mut metrics: Option<Vec<crate::datadogV2::model::GpuBenchmarkMetricDelta>> =
                    None;
                let mut run_id: Option<uuid::Uuid> = None;
                let mut settings: Option<Vec<crate::datadogV2::model::GpuBenchmarkSettingDiff>> =
                    None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkComparisonSource> =
                    None;
                let mut verdict: Option<crate::datadogV2::model::GpuBenchmarkVerdict> = None;
                let mut verdict_reason: Option<String> = None;
                let mut with_run_id: Option<uuid::Uuid> = None;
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
                        "concurrency" => {
                            concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cross_benchmark" => {
                            cross_benchmark =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment_settings" => {
                            deployment_settings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metrics" => {
                            metrics = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "run_id" => {
                            run_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "settings" => {
                            settings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "verdict_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            verdict_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "with_run_id" => {
                            with_run_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let concurrency =
                    concurrency.ok_or_else(|| M::Error::missing_field("concurrency"))?;
                let cross_benchmark =
                    cross_benchmark.ok_or_else(|| M::Error::missing_field("cross_benchmark"))?;
                let metrics = metrics.ok_or_else(|| M::Error::missing_field("metrics"))?;
                let run_id = run_id.ok_or_else(|| M::Error::missing_field("run_id"))?;
                let settings = settings.ok_or_else(|| M::Error::missing_field("settings"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let verdict = verdict.ok_or_else(|| M::Error::missing_field("verdict"))?;
                let with_run_id =
                    with_run_id.ok_or_else(|| M::Error::missing_field("with_run_id"))?;

                let content = GpuBenchmarkSweepComparisonStep {
                    comparability,
                    concurrency,
                    cross_benchmark,
                    deployment_settings,
                    metrics,
                    run_id,
                    settings,
                    source,
                    verdict,
                    verdict_reason,
                    with_run_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepComparisonStepVisitor)
    }
}
