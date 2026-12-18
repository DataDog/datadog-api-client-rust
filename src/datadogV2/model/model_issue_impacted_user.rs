// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An user affected by the issue.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueImpactedUser {
    /// Number of the issue's error events for this user.
    #[serde(rename = "error_count")]
    pub error_count: i64,
    /// User ID, from the `usr.id` attribute.
    #[serde(rename = "id")]
    pub id: String,
    /// User name or, if absent, user email, from the errors. Omitted when unavailable.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// IDs of the requested segments the user belongs to.
    #[serde(rename = "segment_ids")]
    pub segment_ids: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueImpactedUser {
    pub fn new(error_count: i64, id: String, segment_ids: Vec<String>) -> IssueImpactedUser {
        IssueImpactedUser {
            error_count,
            id,
            name: None,
            segment_ids,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl<'de> Deserialize<'de> for IssueImpactedUser {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueImpactedUserVisitor;
        impl<'a> Visitor<'a> for IssueImpactedUserVisitor {
            type Value = IssueImpactedUser;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut error_count: Option<i64> = None;
                let mut id: Option<String> = None;
                let mut name: Option<String> = None;
                let mut segment_ids: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "error_count" => {
                            error_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "segment_ids" => {
                            segment_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let error_count =
                    error_count.ok_or_else(|| M::Error::missing_field("error_count"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let segment_ids =
                    segment_ids.ok_or_else(|| M::Error::missing_field("segment_ids"))?;

                let content = IssueImpactedUser {
                    error_count,
                    id,
                    name,
                    segment_ids,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueImpactedUserVisitor)
    }
}
