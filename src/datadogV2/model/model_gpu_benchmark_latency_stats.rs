// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Percentiles, mean and standard deviation of a latency over the successful requests, in milliseconds.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkLatencyStats {
    /// Mean.
    #[serde(rename = "mean")]
    pub mean: Option<f64>,
    /// Median.
    #[serde(rename = "p50")]
    pub p50: Option<f64>,
    /// 90th percentile.
    #[serde(rename = "p90")]
    pub p90: Option<f64>,
    /// 99th percentile.
    #[serde(rename = "p99")]
    pub p99: Option<f64>,
    /// Standard deviation.
    #[serde(rename = "std")]
    pub std: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkLatencyStats {
    pub fn new() -> GpuBenchmarkLatencyStats {
        GpuBenchmarkLatencyStats {
            mean: None,
            p50: None,
            p90: None,
            p99: None,
            std: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn mean(mut self, value: f64) -> Self {
        self.mean = Some(value);
        self
    }

    pub fn p50(mut self, value: f64) -> Self {
        self.p50 = Some(value);
        self
    }

    pub fn p90(mut self, value: f64) -> Self {
        self.p90 = Some(value);
        self
    }

    pub fn p99(mut self, value: f64) -> Self {
        self.p99 = Some(value);
        self
    }

    pub fn std(mut self, value: f64) -> Self {
        self.std = Some(value);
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

impl Default for GpuBenchmarkLatencyStats {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkLatencyStats {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkLatencyStatsVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkLatencyStatsVisitor {
            type Value = GpuBenchmarkLatencyStats;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut mean: Option<f64> = None;
                let mut p50: Option<f64> = None;
                let mut p90: Option<f64> = None;
                let mut p99: Option<f64> = None;
                let mut std: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "mean" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            mean = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "p50" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            p50 = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "p90" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            p90 = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "p99" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            p99 = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "std" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            std = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GpuBenchmarkLatencyStats {
                    mean,
                    p50,
                    p90,
                    p99,
                    std,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkLatencyStatsVisitor)
    }
}
