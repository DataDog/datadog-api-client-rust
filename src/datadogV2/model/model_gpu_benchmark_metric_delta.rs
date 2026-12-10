// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// One headline number of both runs. `base` is the run compared with.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkMetricDelta {
    /// The value of the run compared with.
    #[serde(rename = "base")]
    pub base: Option<f64>,
    /// Whether the change is an improvement. Omitted when it is within noise.
    #[serde(rename = "better")]
    pub better: Option<bool>,
    /// (value − base) ÷ base, in percent.
    #[serde(rename = "delta_pct")]
    pub delta_pct: Option<f64>,
    /// Whether a higher value is better, as for throughput, or worse, as for latency.
    #[serde(rename = "higher_is_better")]
    pub higher_is_better: bool,
    /// The metric: `ttft_p50_ms`, `itl_p90_ms`, `interactivity_p50` (1000 ÷ time per output token), `output_token_throughput`, `session_e2e_p50_s`, `cost_per_million_output_tokens_usd` and others.
    #[serde(rename = "metric")]
    pub metric: String,
    /// The p-value of the Welch t-test, for means.
    #[serde(rename = "p_value")]
    pub p_value: Option<f64>,
    /// Whether a delta is beyond noise: the Welch t-test (p < 0.05) for means, a 2% band otherwise.
    #[serde(rename = "significance")]
    pub significance: Option<crate::datadogV2::model::GpuBenchmarkMetricSignificance>,
    /// The value of the run.
    #[serde(rename = "value")]
    pub value: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkMetricDelta {
    pub fn new(higher_is_better: bool, metric: String) -> GpuBenchmarkMetricDelta {
        GpuBenchmarkMetricDelta {
            base: None,
            better: None,
            delta_pct: None,
            higher_is_better,
            metric,
            p_value: None,
            significance: None,
            value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn base(mut self, value: f64) -> Self {
        self.base = Some(value);
        self
    }

    pub fn better(mut self, value: bool) -> Self {
        self.better = Some(value);
        self
    }

    pub fn delta_pct(mut self, value: f64) -> Self {
        self.delta_pct = Some(value);
        self
    }

    pub fn p_value(mut self, value: f64) -> Self {
        self.p_value = Some(value);
        self
    }

    pub fn significance(
        mut self,
        value: crate::datadogV2::model::GpuBenchmarkMetricSignificance,
    ) -> Self {
        self.significance = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkMetricDelta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkMetricDeltaVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkMetricDeltaVisitor {
            type Value = GpuBenchmarkMetricDelta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut base: Option<f64> = None;
                let mut better: Option<bool> = None;
                let mut delta_pct: Option<f64> = None;
                let mut higher_is_better: Option<bool> = None;
                let mut metric: Option<String> = None;
                let mut p_value: Option<f64> = None;
                let mut significance: Option<
                    crate::datadogV2::model::GpuBenchmarkMetricSignificance,
                > = None;
                let mut value: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "base" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            base = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "better" => {
                            if v.is_null() {
                                continue;
                            }
                            better = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "delta_pct" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            delta_pct = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "higher_is_better" => {
                            higher_is_better =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metric" => {
                            metric = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "p_value" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            p_value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "significance" => {
                            if v.is_null() {
                                continue;
                            }
                            significance =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _significance) = significance {
                                match _significance {
                                    crate::datadogV2::model::GpuBenchmarkMetricSignificance::UnparsedObject(_significance) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "value" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let higher_is_better =
                    higher_is_better.ok_or_else(|| M::Error::missing_field("higher_is_better"))?;
                let metric = metric.ok_or_else(|| M::Error::missing_field("metric"))?;

                let content = GpuBenchmarkMetricDelta {
                    base,
                    better,
                    delta_pct,
                    higher_is_better,
                    metric,
                    p_value,
                    significance,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkMetricDeltaVisitor)
    }
}
