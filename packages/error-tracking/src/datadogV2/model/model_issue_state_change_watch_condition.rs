// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A leaf condition of the watch that was met. Met conditions inside `ANY` and `ALL` are listed flat,
/// and a composite that was not met contributes none of its conditions.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStateChangeWatchCondition {
    /// Timestamp when the `ELAPSED_TIME` condition was met.
    #[serde(rename = "deadline")]
    pub deadline: Option<chrono::DateTime<chrono::Utc>>,
    /// Time that must elapse for the condition to be met, as a Go duration string.
    #[serde(rename = "duration")]
    pub duration: Option<String>,
    /// Kind of the watch condition that was met.
    #[serde(rename = "kind")]
    pub kind: crate::datadogV2::model::IssueStateChangeWatchConditionKind,
    /// Count observed when the condition was met, in the same unit as `threshold`.
    #[serde(rename = "observed_count")]
    pub observed_count: Option<i64>,
    /// Attributes whose distinct values `CARDINALITY` counts.
    #[serde(rename = "projection")]
    pub projection: Option<Vec<String>>,
    /// Number of occurrences, or of distinct values for `CARDINALITY`, that triggers the condition.
    #[serde(rename = "threshold")]
    pub threshold: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStateChangeWatchCondition {
    pub fn new(
        kind: crate::datadogV2::model::IssueStateChangeWatchConditionKind,
    ) -> IssueStateChangeWatchCondition {
        IssueStateChangeWatchCondition {
            deadline: None,
            duration: None,
            kind,
            observed_count: None,
            projection: None,
            threshold: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn deadline(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.deadline = Some(value);
        self
    }

    pub fn duration(mut self, value: String) -> Self {
        self.duration = Some(value);
        self
    }

    pub fn observed_count(mut self, value: i64) -> Self {
        self.observed_count = Some(value);
        self
    }

    pub fn projection(mut self, value: Vec<String>) -> Self {
        self.projection = Some(value);
        self
    }

    pub fn threshold(mut self, value: i64) -> Self {
        self.threshold = Some(value);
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

impl<'de> Deserialize<'de> for IssueStateChangeWatchCondition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStateChangeWatchConditionVisitor;
        impl<'a> Visitor<'a> for IssueStateChangeWatchConditionVisitor {
            type Value = IssueStateChangeWatchCondition;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut deadline: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut duration: Option<String> = None;
                let mut kind: Option<crate::datadogV2::model::IssueStateChangeWatchConditionKind> =
                    None;
                let mut observed_count: Option<i64> = None;
                let mut projection: Option<Vec<String>> = None;
                let mut threshold: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "deadline" => {
                            if v.is_null() {
                                continue;
                            }
                            deadline = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "duration" => {
                            if v.is_null() {
                                continue;
                            }
                            duration = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV2::model::IssueStateChangeWatchConditionKind::UnparsedObject(_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "observed_count" => {
                            if v.is_null() {
                                continue;
                            }
                            observed_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "projection" => {
                            if v.is_null() {
                                continue;
                            }
                            projection = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "threshold" => {
                            if v.is_null() {
                                continue;
                            }
                            threshold = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;

                let content = IssueStateChangeWatchCondition {
                    deadline,
                    duration,
                    kind,
                    observed_count,
                    projection,
                    threshold,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStateChangeWatchConditionVisitor)
    }
}
