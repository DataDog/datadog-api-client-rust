// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The users affected by the issue in the time window, from the errors' `usr.id` attribute. Errors without a
/// user aren't counted.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueImpactedUsersAttributes {
    /// Exact number of distinct users affected by the issue in the time window.
    #[serde(rename = "distinct_count")]
    pub distinct_count: i64,
    /// Number of the issue's error events tied to a user. An error reported by several sources, such as an
    /// APM span and a log, counts once per source.
    #[serde(rename = "error_count")]
    pub error_count: i64,
    /// One entry per requested segment found in the organization, in the requested order, including segments
    /// without affected users. Empty without `filter[segment_ids]` or `filter[segment_names]`, or when
    /// `segments_unavailable` is true.
    #[serde(rename = "segments")]
    pub segments: Vec<crate::datadogV2::model::IssueImpactedSegment>,
    /// Whether segment data couldn't be retrieved, for example because Product Analytics isn't enabled for the
    /// organization. The users are still listed, with empty `segment_ids`.
    #[serde(rename = "segments_unavailable")]
    pub segments_unavailable: bool,
    /// Whether the list omits affected users that it could include, because it reached its size limit. With
    /// `filter[segment_only]`, only users of the requested segments count.
    #[serde(rename = "truncated")]
    pub truncated: bool,
    /// The `page[size]` users with the most errors, then the `page[size]` users with the most errors of each
    /// requested segment, most errors first. With `filter[segment_only]`, only the users of each requested
    /// segment.
    #[serde(rename = "users")]
    pub users: Vec<crate::datadogV2::model::IssueImpactedUser>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueImpactedUsersAttributes {
    pub fn new(
        distinct_count: i64,
        error_count: i64,
        segments: Vec<crate::datadogV2::model::IssueImpactedSegment>,
        segments_unavailable: bool,
        truncated: bool,
        users: Vec<crate::datadogV2::model::IssueImpactedUser>,
    ) -> IssueImpactedUsersAttributes {
        IssueImpactedUsersAttributes {
            distinct_count,
            error_count,
            segments,
            segments_unavailable,
            truncated,
            users,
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

impl<'de> Deserialize<'de> for IssueImpactedUsersAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueImpactedUsersAttributesVisitor;
        impl<'a> Visitor<'a> for IssueImpactedUsersAttributesVisitor {
            type Value = IssueImpactedUsersAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut distinct_count: Option<i64> = None;
                let mut error_count: Option<i64> = None;
                let mut segments: Option<Vec<crate::datadogV2::model::IssueImpactedSegment>> = None;
                let mut segments_unavailable: Option<bool> = None;
                let mut truncated: Option<bool> = None;
                let mut users: Option<Vec<crate::datadogV2::model::IssueImpactedUser>> = None;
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
                        "segments" => {
                            segments = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "segments_unavailable" => {
                            segments_unavailable =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "truncated" => {
                            truncated = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "users" => {
                            users = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let segments = segments.ok_or_else(|| M::Error::missing_field("segments"))?;
                let segments_unavailable = segments_unavailable
                    .ok_or_else(|| M::Error::missing_field("segments_unavailable"))?;
                let truncated = truncated.ok_or_else(|| M::Error::missing_field("truncated"))?;
                let users = users.ok_or_else(|| M::Error::missing_field("users"))?;

                let content = IssueImpactedUsersAttributes {
                    distinct_count,
                    error_count,
                    segments,
                    segments_unavailable,
                    truncated,
                    users,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueImpactedUsersAttributesVisitor)
    }
}
