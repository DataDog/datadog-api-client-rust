// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The pull request event that changed the state.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStateChangePullRequest {
    /// What happened to the pull request.
    #[serde(rename = "event")]
    pub event: crate::datadogV2::model::IssueStateChangePullRequestEvent,
    /// Pull request identifier.
    #[serde(rename = "id")]
    pub id: String,
    /// URL of the pull request.
    #[serde(rename = "url")]
    pub url: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStateChangePullRequest {
    pub fn new(
        event: crate::datadogV2::model::IssueStateChangePullRequestEvent,
        id: String,
        url: String,
    ) -> IssueStateChangePullRequest {
        IssueStateChangePullRequest {
            event,
            id,
            url,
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

impl<'de> Deserialize<'de> for IssueStateChangePullRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStateChangePullRequestVisitor;
        impl<'a> Visitor<'a> for IssueStateChangePullRequestVisitor {
            type Value = IssueStateChangePullRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut event: Option<crate::datadogV2::model::IssueStateChangePullRequestEvent> =
                    None;
                let mut id: Option<String> = None;
                let mut url: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "event" => {
                            event = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _event) = event {
                                match _event {
                                    crate::datadogV2::model::IssueStateChangePullRequestEvent::UnparsedObject(_event) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "url" => {
                            url = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let event = event.ok_or_else(|| M::Error::missing_field("event"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let url = url.ok_or_else(|| M::Error::missing_field("url"))?;

                let content = IssueStateChangePullRequest {
                    event,
                    id,
                    url,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStateChangePullRequestVisitor)
    }
}
