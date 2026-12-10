// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The sessions replayed during the run's profiling phase, end to end. Only for runs that
/// replay traces, with a scenario or a dataset. A session is a root session and the
/// subagents it spawned, such as one agentic investigation. Only the completed sessions,
/// those the end of a fixed-duration phase didn't cut, count in the durations and the
/// rate.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSessionSummary {
    /// Number of sessions completed.
    #[serde(rename = "completed")]
    pub completed: i64,
    /// Percentiles and mean of the end-to-end duration of the completed sessions, in seconds.
    #[serde(rename = "e2e_s")]
    pub e2e_s: crate::datadogV2::model::GpuBenchmarkSessionDurationStats,
    /// Sessions completed per hour.
    #[serde(rename = "per_hour")]
    pub per_hour: Option<f64>,
    /// Number of sessions started.
    #[serde(rename = "started")]
    pub started: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSessionSummary {
    pub fn new(
        completed: i64,
        e2e_s: crate::datadogV2::model::GpuBenchmarkSessionDurationStats,
        started: i64,
    ) -> GpuBenchmarkSessionSummary {
        GpuBenchmarkSessionSummary {
            completed,
            e2e_s,
            per_hour: None,
            started,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn per_hour(mut self, value: f64) -> Self {
        self.per_hour = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSessionSummary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSessionSummaryVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSessionSummaryVisitor {
            type Value = GpuBenchmarkSessionSummary;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut completed: Option<i64> = None;
                let mut e2e_s: Option<crate::datadogV2::model::GpuBenchmarkSessionDurationStats> =
                    None;
                let mut per_hour: Option<f64> = None;
                let mut started: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "completed" => {
                            completed = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "e2e_s" => {
                            e2e_s = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "per_hour" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            per_hour = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "started" => {
                            started = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let completed = completed.ok_or_else(|| M::Error::missing_field("completed"))?;
                let e2e_s = e2e_s.ok_or_else(|| M::Error::missing_field("e2e_s"))?;
                let started = started.ok_or_else(|| M::Error::missing_field("started"))?;

                let content = GpuBenchmarkSessionSummary {
                    completed,
                    e2e_s,
                    per_hour,
                    started,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSessionSummaryVisitor)
    }
}
