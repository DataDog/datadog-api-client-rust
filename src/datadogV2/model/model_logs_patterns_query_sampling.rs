// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// How the sample used to compute the patterns relates to all matching logs. Only returned
/// when `options.scaled` is `true`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogsPatternsQuerySampling {
    /// Whether the patterns were computed on a sample rather than on all matching logs.
    #[serde(rename = "is_sampled")]
    pub is_sampled: bool,
    /// Granularity that estimated counts are rounded to. `1` when counts are exact.
    #[serde(rename = "precision")]
    pub precision: i64,
    /// Number of logs sampled to compute the patterns.
    #[serde(rename = "sampled_log_count")]
    pub sampled_log_count: i64,
    /// Share of the matching logs that were sampled, between 0 and 1.
    #[serde(rename = "sampling_rate")]
    pub sampling_rate: f64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LogsPatternsQuerySampling {
    pub fn new(
        is_sampled: bool,
        precision: i64,
        sampled_log_count: i64,
        sampling_rate: f64,
    ) -> LogsPatternsQuerySampling {
        LogsPatternsQuerySampling {
            is_sampled,
            precision,
            sampled_log_count,
            sampling_rate,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for LogsPatternsQuerySampling {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogsPatternsQuerySamplingVisitor;
        impl<'a> Visitor<'a> for LogsPatternsQuerySamplingVisitor {
            type Value = LogsPatternsQuerySampling;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut is_sampled: Option<bool> = None;
                let mut precision: Option<i64> = None;
                let mut sampled_log_count: Option<i64> = None;
                let mut sampling_rate: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "is_sampled" => {
                            is_sampled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "precision" => {
                            precision = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampled_log_count" => {
                            sampled_log_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampling_rate" => {
                            sampling_rate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let is_sampled = is_sampled.ok_or_else(|| M::Error::missing_field("is_sampled"))?;
                let precision = precision.ok_or_else(|| M::Error::missing_field("precision"))?;
                let sampled_log_count = sampled_log_count
                    .ok_or_else(|| M::Error::missing_field("sampled_log_count"))?;
                let sampling_rate =
                    sampling_rate.ok_or_else(|| M::Error::missing_field("sampling_rate"))?;

                let content = LogsPatternsQuerySampling {
                    is_sampled,
                    precision,
                    sampled_log_count,
                    sampling_rate,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LogsPatternsQuerySamplingVisitor)
    }
}
