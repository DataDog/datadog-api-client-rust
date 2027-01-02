// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A pattern and the logs that match it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogsPattern {
    /// Number of logs extrapolated from the sample to all matching logs.
    #[serde(rename = "estimated_count")]
    pub estimated_count: Option<crate::datadogV2::model::LogsPatternCountEstimate>,
    /// Estimated number of matching logs that belong to the pattern, for each time bucket.
    /// Only returned when `options.scaled` is `true`.
    #[serde(rename = "estimated_count_by_time_bucket")]
    pub estimated_count_by_time_bucket:
        Option<Vec<crate::datadogV2::model::LogsPatternCountEstimate>>,
    /// Timestamp of the oldest sampled log that matches the pattern.
    #[serde(rename = "first_seen")]
    pub first_seen: chrono::DateTime<chrono::Utc>,
    /// Values of the `group_by` attributes shared by the logs of the pattern. Empty when
    /// `group_by` is an empty array.
    #[serde(rename = "group")]
    pub group: std::collections::BTreeMap<String, String>,
    /// Timestamp of the most recent sampled log that matches the pattern.
    #[serde(rename = "last_seen")]
    pub last_seen: chrono::DateTime<chrono::Utc>,
    /// Text of the logs, with its variable parts replaced by wildcards (`*`).
    #[serde(rename = "pattern")]
    pub pattern: String,
    /// Share of the matching logs that belong to the pattern, between 0 and 100.
    /// Only returned when `options.scaled` is `true`.
    #[serde(rename = "percent_of_logs")]
    pub percent_of_logs: Option<f64>,
    /// Search query that matches the logs of the pattern.
    #[serde(rename = "query")]
    pub query: String,
    /// Position of the pattern, starting at 1 for the most frequent one.
    #[serde(rename = "rank")]
    pub rank: i64,
    /// Number of sampled logs that match the pattern.
    #[serde(rename = "sampled_count")]
    pub sampled_count: i64,
    /// Number of sampled logs that match the pattern, for each time bucket, from the oldest to
    /// the most recent. See `data.attributes.time_range` for the bucket bounds.
    #[serde(rename = "sampled_count_by_time_bucket")]
    pub sampled_count_by_time_bucket: Vec<i64>,
    /// Sample logs that match the pattern.
    #[serde(rename = "samples")]
    pub samples: Vec<crate::datadogV2::model::LogsPatternSample>,
    /// Index that holds the most sampled logs of the pattern.
    #[serde(rename = "top_index")]
    pub top_index: Option<crate::datadogV2::model::LogsPatternTopIndex>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LogsPattern {
    pub fn new(
        first_seen: chrono::DateTime<chrono::Utc>,
        group: std::collections::BTreeMap<String, String>,
        last_seen: chrono::DateTime<chrono::Utc>,
        pattern: String,
        query: String,
        rank: i64,
        sampled_count: i64,
        sampled_count_by_time_bucket: Vec<i64>,
        samples: Vec<crate::datadogV2::model::LogsPatternSample>,
    ) -> LogsPattern {
        LogsPattern {
            estimated_count: None,
            estimated_count_by_time_bucket: None,
            first_seen,
            group,
            last_seen,
            pattern,
            percent_of_logs: None,
            query,
            rank,
            sampled_count,
            sampled_count_by_time_bucket,
            samples,
            top_index: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn estimated_count(
        mut self,
        value: crate::datadogV2::model::LogsPatternCountEstimate,
    ) -> Self {
        self.estimated_count = Some(value);
        self
    }

    pub fn estimated_count_by_time_bucket(
        mut self,
        value: Vec<crate::datadogV2::model::LogsPatternCountEstimate>,
    ) -> Self {
        self.estimated_count_by_time_bucket = Some(value);
        self
    }

    pub fn percent_of_logs(mut self, value: f64) -> Self {
        self.percent_of_logs = Some(value);
        self
    }

    pub fn top_index(mut self, value: crate::datadogV2::model::LogsPatternTopIndex) -> Self {
        self.top_index = Some(value);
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

impl<'de> Deserialize<'de> for LogsPattern {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogsPatternVisitor;
        impl<'a> Visitor<'a> for LogsPatternVisitor {
            type Value = LogsPattern;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut estimated_count: Option<crate::datadogV2::model::LogsPatternCountEstimate> =
                    None;
                let mut estimated_count_by_time_bucket: Option<
                    Vec<crate::datadogV2::model::LogsPatternCountEstimate>,
                > = None;
                let mut first_seen: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut group: Option<std::collections::BTreeMap<String, String>> = None;
                let mut last_seen: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut pattern: Option<String> = None;
                let mut percent_of_logs: Option<f64> = None;
                let mut query: Option<String> = None;
                let mut rank: Option<i64> = None;
                let mut sampled_count: Option<i64> = None;
                let mut sampled_count_by_time_bucket: Option<Vec<i64>> = None;
                let mut samples: Option<Vec<crate::datadogV2::model::LogsPatternSample>> = None;
                let mut top_index: Option<crate::datadogV2::model::LogsPatternTopIndex> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "estimated_count" => {
                            if v.is_null() {
                                continue;
                            }
                            estimated_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "estimated_count_by_time_bucket" => {
                            if v.is_null() {
                                continue;
                            }
                            estimated_count_by_time_bucket =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "first_seen" => {
                            first_seen = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group" => {
                            group = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_seen" => {
                            last_seen = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pattern" => {
                            pattern = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "percent_of_logs" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            percent_of_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rank" => {
                            rank = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampled_count" => {
                            sampled_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampled_count_by_time_bucket" => {
                            sampled_count_by_time_bucket =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "samples" => {
                            samples = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "top_index" => {
                            if v.is_null() {
                                continue;
                            }
                            top_index = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let first_seen = first_seen.ok_or_else(|| M::Error::missing_field("first_seen"))?;
                let group = group.ok_or_else(|| M::Error::missing_field("group"))?;
                let last_seen = last_seen.ok_or_else(|| M::Error::missing_field("last_seen"))?;
                let pattern = pattern.ok_or_else(|| M::Error::missing_field("pattern"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let rank = rank.ok_or_else(|| M::Error::missing_field("rank"))?;
                let sampled_count =
                    sampled_count.ok_or_else(|| M::Error::missing_field("sampled_count"))?;
                let sampled_count_by_time_bucket = sampled_count_by_time_bucket
                    .ok_or_else(|| M::Error::missing_field("sampled_count_by_time_bucket"))?;
                let samples = samples.ok_or_else(|| M::Error::missing_field("samples"))?;

                let content = LogsPattern {
                    estimated_count,
                    estimated_count_by_time_bucket,
                    first_seen,
                    group,
                    last_seen,
                    pattern,
                    percent_of_logs,
                    query,
                    rank,
                    sampled_count,
                    sampled_count_by_time_bucket,
                    samples,
                    top_index,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LogsPatternVisitor)
    }
}
