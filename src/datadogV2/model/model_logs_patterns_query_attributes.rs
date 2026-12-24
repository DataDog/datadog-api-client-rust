// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Status and results of a logs patterns query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogsPatternsQueryAttributes {
    /// Number of logs matching the query.
    #[serde(rename = "log_count")]
    pub log_count: Option<i64>,
    /// Number of patterns found, including the ones not returned in `patterns`.
    #[serde(rename = "pattern_count")]
    pub pattern_count: Option<i64>,
    /// Patterns, from the most to the least frequent.
    #[serde(rename = "patterns")]
    pub patterns: Option<Vec<crate::datadogV2::model::LogsPattern>>,
    /// How the sample used to compute the patterns relates to all matching logs. Only returned
    /// when `options.scaled` is `true`.
    #[serde(rename = "sampling")]
    pub sampling: Option<crate::datadogV2::model::LogsPatternsQuerySampling>,
    /// Execution status of the query. While it is `running`, poll the query to get more
    /// complete results.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::LogsPatternsQueryStatus,
    /// Time range of the query, with relative bounds such as `now-15m` resolved when the query
    /// started. The time buckets split it into equal intervals: with `n` buckets, bucket `i`
    /// (from `0`) starts at `from + i * (to - from) / n`.
    #[serde(rename = "time_range")]
    pub time_range: crate::datadogV2::model::LogsPatternsQueryTimeRange,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LogsPatternsQueryAttributes {
    pub fn new(
        status: crate::datadogV2::model::LogsPatternsQueryStatus,
        time_range: crate::datadogV2::model::LogsPatternsQueryTimeRange,
    ) -> LogsPatternsQueryAttributes {
        LogsPatternsQueryAttributes {
            log_count: None,
            pattern_count: None,
            patterns: None,
            sampling: None,
            status,
            time_range,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn log_count(mut self, value: i64) -> Self {
        self.log_count = Some(value);
        self
    }

    pub fn pattern_count(mut self, value: i64) -> Self {
        self.pattern_count = Some(value);
        self
    }

    pub fn patterns(mut self, value: Vec<crate::datadogV2::model::LogsPattern>) -> Self {
        self.patterns = Some(value);
        self
    }

    pub fn sampling(mut self, value: crate::datadogV2::model::LogsPatternsQuerySampling) -> Self {
        self.sampling = Some(value);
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

impl<'de> Deserialize<'de> for LogsPatternsQueryAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogsPatternsQueryAttributesVisitor;
        impl<'a> Visitor<'a> for LogsPatternsQueryAttributesVisitor {
            type Value = LogsPatternsQueryAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut log_count: Option<i64> = None;
                let mut pattern_count: Option<i64> = None;
                let mut patterns: Option<Vec<crate::datadogV2::model::LogsPattern>> = None;
                let mut sampling: Option<crate::datadogV2::model::LogsPatternsQuerySampling> = None;
                let mut status: Option<crate::datadogV2::model::LogsPatternsQueryStatus> = None;
                let mut time_range: Option<crate::datadogV2::model::LogsPatternsQueryTimeRange> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "log_count" => {
                            if v.is_null() {
                                continue;
                            }
                            log_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pattern_count" => {
                            if v.is_null() {
                                continue;
                            }
                            pattern_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "patterns" => {
                            if v.is_null() {
                                continue;
                            }
                            patterns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampling" => {
                            if v.is_null() {
                                continue;
                            }
                            sampling = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::LogsPatternsQueryStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "time_range" => {
                            time_range = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let time_range = time_range.ok_or_else(|| M::Error::missing_field("time_range"))?;

                let content = LogsPatternsQueryAttributes {
                    log_count,
                    pattern_count,
                    patterns,
                    sampling,
                    status,
                    time_range,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LogsPatternsQueryAttributesVisitor)
    }
}
