// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The affected accounts or users that belong to a Product Analytics segment.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueImpactedSegment {
    /// Exact number of distinct affected accounts or users of the segment.
    #[serde(rename = "distinct_count")]
    pub distinct_count: i64,
    /// Number of the issue's error events for the accounts or users of the segment.
    #[serde(rename = "error_count")]
    pub error_count: i64,
    /// Segment ID.
    #[serde(rename = "id")]
    pub id: String,
    /// Segment name.
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueImpactedSegment {
    pub fn new(
        distinct_count: i64,
        error_count: i64,
        id: String,
        name: String,
    ) -> IssueImpactedSegment {
        IssueImpactedSegment {
            distinct_count,
            error_count,
            id,
            name,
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

impl<'de> Deserialize<'de> for IssueImpactedSegment {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueImpactedSegmentVisitor;
        impl<'a> Visitor<'a> for IssueImpactedSegmentVisitor {
            type Value = IssueImpactedSegment;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut distinct_count: Option<i64> = None;
                let mut error_count: Option<i64> = None;
                let mut id: Option<String> = None;
                let mut name: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "distinct_count" => {
                            distinct_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "error_count" => {
                            error_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let distinct_count =
                    distinct_count.ok_or_else(|| M::Error::missing_field("distinct_count"))?;
                let error_count =
                    error_count.ok_or_else(|| M::Error::missing_field("error_count"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = IssueImpactedSegment {
                    distinct_count,
                    error_count,
                    id,
                    name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueImpactedSegmentVisitor)
    }
}
