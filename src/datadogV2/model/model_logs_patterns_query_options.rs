// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Options that control how the patterns are computed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogsPatternsQueryOptions {
    /// Whether logs with an empty or missing `pattern_field` are left out of the patterns.
    #[serde(rename = "ignore_empty_values")]
    pub ignore_empty_values: Option<bool>,
    /// Maximum number of matching logs sampled to compute the patterns. When more logs
    /// match the query, the patterns are computed on a sample of them.
    #[serde(rename = "sample_size")]
    pub sample_size: Option<i32>,
    /// Maximum number of sample logs returned for each pattern.
    #[serde(rename = "samples_per_pattern")]
    pub samples_per_pattern: Option<i32>,
    /// Whether pattern counts are also extrapolated from the sample to all matching logs.
    /// When `false`, the counts cover only the sampled logs.
    #[serde(rename = "scaled")]
    pub scaled: Option<bool>,
    /// Number of time buckets in the volume timeseries of each pattern. The buckets split
    /// the time range of the query into intervals of equal length, returned in
    /// `data.attributes.time_range`.
    #[serde(rename = "time_buckets")]
    pub time_buckets: Option<i32>,
    /// Timezone used to resolve date math in `filter.from` and `filter.to`. It can be
    /// GMT, UTC, an offset from UTC (such as UTC+1), or a Timezone Database identifier
    /// (such as America/New_York).
    #[serde(rename = "timezone")]
    pub timezone: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LogsPatternsQueryOptions {
    pub fn new() -> LogsPatternsQueryOptions {
        LogsPatternsQueryOptions {
            ignore_empty_values: None,
            sample_size: None,
            samples_per_pattern: None,
            scaled: None,
            time_buckets: None,
            timezone: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn ignore_empty_values(mut self, value: bool) -> Self {
        self.ignore_empty_values = Some(value);
        self
    }

    pub fn sample_size(mut self, value: i32) -> Self {
        self.sample_size = Some(value);
        self
    }

    pub fn samples_per_pattern(mut self, value: i32) -> Self {
        self.samples_per_pattern = Some(value);
        self
    }

    pub fn scaled(mut self, value: bool) -> Self {
        self.scaled = Some(value);
        self
    }

    pub fn time_buckets(mut self, value: i32) -> Self {
        self.time_buckets = Some(value);
        self
    }

    pub fn timezone(mut self, value: String) -> Self {
        self.timezone = Some(value);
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

impl Default for LogsPatternsQueryOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LogsPatternsQueryOptions {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogsPatternsQueryOptionsVisitor;
        impl<'a> Visitor<'a> for LogsPatternsQueryOptionsVisitor {
            type Value = LogsPatternsQueryOptions;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut ignore_empty_values: Option<bool> = None;
                let mut sample_size: Option<i32> = None;
                let mut samples_per_pattern: Option<i32> = None;
                let mut scaled: Option<bool> = None;
                let mut time_buckets: Option<i32> = None;
                let mut timezone: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "ignore_empty_values" => {
                            if v.is_null() {
                                continue;
                            }
                            ignore_empty_values =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sample_size" => {
                            if v.is_null() {
                                continue;
                            }
                            sample_size =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "samples_per_pattern" => {
                            if v.is_null() {
                                continue;
                            }
                            samples_per_pattern =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scaled" => {
                            if v.is_null() {
                                continue;
                            }
                            scaled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "time_buckets" => {
                            if v.is_null() {
                                continue;
                            }
                            time_buckets =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "timezone" => {
                            if v.is_null() {
                                continue;
                            }
                            timezone = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = LogsPatternsQueryOptions {
                    ignore_empty_values,
                    sample_size,
                    samples_per_pattern,
                    scaled,
                    time_buckets,
                    timezone,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LogsPatternsQueryOptionsVisitor)
    }
}
