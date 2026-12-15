// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A state change caused by a pull request linked to the issue, such as the merge of a fix.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStateChangeByPullRequestLinkAttributes {
    /// Timestamp of the state change.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// State of the issue
    #[serde(rename = "next")]
    pub next: crate::datadogV2::model::IssueState,
    /// State of the issue
    #[serde(rename = "previous")]
    pub previous: crate::datadogV2::model::IssueState,
    /// The pull request event that changed the state.
    #[serde(rename = "pull_request")]
    pub pull_request: Option<crate::datadogV2::model::IssueStateChangePullRequest>,
    /// Why the issue state changed.
    #[serde(rename = "reason")]
    pub reason: crate::datadogV2::model::IssueStateChangeByPullRequestLinkReason,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStateChangeByPullRequestLinkAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        next: crate::datadogV2::model::IssueState,
        previous: crate::datadogV2::model::IssueState,
        reason: crate::datadogV2::model::IssueStateChangeByPullRequestLinkReason,
    ) -> IssueStateChangeByPullRequestLinkAttributes {
        IssueStateChangeByPullRequestLinkAttributes {
            created_at,
            next,
            previous,
            pull_request: None,
            reason,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn pull_request(
        mut self,
        value: crate::datadogV2::model::IssueStateChangePullRequest,
    ) -> Self {
        self.pull_request = Some(value);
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

impl<'de> Deserialize<'de> for IssueStateChangeByPullRequestLinkAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStateChangeByPullRequestLinkAttributesVisitor;
        impl<'a> Visitor<'a> for IssueStateChangeByPullRequestLinkAttributesVisitor {
            type Value = IssueStateChangeByPullRequestLinkAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut next: Option<crate::datadogV2::model::IssueState> = None;
                let mut previous: Option<crate::datadogV2::model::IssueState> = None;
                let mut pull_request: Option<crate::datadogV2::model::IssueStateChangePullRequest> =
                    None;
                let mut reason: Option<
                    crate::datadogV2::model::IssueStateChangeByPullRequestLinkReason,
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
                        "pull_request" => {
                            if v.is_null() {
                                continue;
                            }
                            pull_request =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _reason) = reason {
                                match _reason {
                                    crate::datadogV2::model::IssueStateChangeByPullRequestLinkReason::UnparsedObject(_reason) => {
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

                let content = IssueStateChangeByPullRequestLinkAttributes {
                    created_at,
                    next,
                    previous,
                    pull_request,
                    reason,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStateChangeByPullRequestLinkAttributesVisitor)
    }
}
