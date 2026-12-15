// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A resolution made by Error Tracking
/// because the issue stopped occurring and the versions where it was detected no longer run.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStateChangeByAutoResolveVersionAwareAttributes {
    /// Timestamp of the state change.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Timestamp of the last error of the issue before it was resolved.
    #[serde(rename = "issue_last_seen")]
    pub issue_last_seen: Option<chrono::DateTime<chrono::Utc>>,
    /// Version of the last error of the issue before it was resolved.
    #[serde(rename = "issue_last_seen_version")]
    pub issue_last_seen_version: Option<String>,
    /// State of the issue
    #[serde(rename = "next")]
    pub next: crate::datadogV2::model::IssueState,
    /// State of the issue
    #[serde(rename = "previous")]
    pub previous: crate::datadogV2::model::IssueState,
    /// Why the issue state changed.
    #[serde(rename = "reason")]
    pub reason: crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareReason,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStateChangeByAutoResolveVersionAwareAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        next: crate::datadogV2::model::IssueState,
        previous: crate::datadogV2::model::IssueState,
        reason: crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareReason,
    ) -> IssueStateChangeByAutoResolveVersionAwareAttributes {
        IssueStateChangeByAutoResolveVersionAwareAttributes {
            created_at,
            issue_last_seen: None,
            issue_last_seen_version: None,
            next,
            previous,
            reason,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn issue_last_seen(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.issue_last_seen = Some(value);
        self
    }

    pub fn issue_last_seen_version(mut self, value: String) -> Self {
        self.issue_last_seen_version = Some(value);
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

impl<'de> Deserialize<'de> for IssueStateChangeByAutoResolveVersionAwareAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStateChangeByAutoResolveVersionAwareAttributesVisitor;
        impl<'a> Visitor<'a> for IssueStateChangeByAutoResolveVersionAwareAttributesVisitor {
            type Value = IssueStateChangeByAutoResolveVersionAwareAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut issue_last_seen: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut issue_last_seen_version: Option<String> = None;
                let mut next: Option<crate::datadogV2::model::IssueState> = None;
                let mut previous: Option<crate::datadogV2::model::IssueState> = None;
                let mut reason: Option<
                    crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareReason,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "issue_last_seen" => {
                            if v.is_null() {
                                continue;
                            }
                            issue_last_seen =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "issue_last_seen_version" => {
                            if v.is_null() {
                                continue;
                            }
                            issue_last_seen_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "next" => {
                            next = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _next) = next {
                                match _next {
                                    crate::datadogV2::model::IssueState::UnparsedObject(_next) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "previous" => {
                            previous = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _previous) = previous {
                                match _previous {
                                    crate::datadogV2::model::IssueState::UnparsedObject(
                                        _previous,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "reason" => {
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _reason) = reason {
                                match _reason {
                                    crate::datadogV2::model::IssueStateChangeByAutoResolveVersionAwareReason::UnparsedObject(_reason) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let next = next.ok_or_else(|| M::Error::missing_field("next"))?;
                let previous = previous.ok_or_else(|| M::Error::missing_field("previous"))?;
                let reason = reason.ok_or_else(|| M::Error::missing_field("reason"))?;

                let content = IssueStateChangeByAutoResolveVersionAwareAttributes {
                    created_at,
                    issue_last_seen,
                    issue_last_seen_version,
                    next,
                    previous,
                    reason,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStateChangeByAutoResolveVersionAwareAttributesVisitor)
    }
}
