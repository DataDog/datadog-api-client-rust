// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for partially updating a situational knowledge entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeUpdateAttributes {
    /// Updated data source scope (maximum 100 bytes). Omit to leave it unchanged, or pass `null` to clear it.
    #[serde(
        rename = "applicable_datasource",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub applicable_datasource: Option<Option<String>>,
    /// Updated situational knowledge statement (maximum 1,000 bytes).
    #[serde(rename = "content")]
    pub content: Option<String>,
    /// Version number for optimistic locking. Returns `409 Conflict` if the entry changed.
    /// Required when approving a `pending_approval` entry; an approval without it returns `400 Bad Request`.
    #[serde(rename = "expected_version")]
    pub expected_version: Option<i64>,
    /// Updated `RFC3339` UTC expiration timestamp. Omit to leave it unchanged, or pass `null` to clear it so the entry never expires.
    #[serde(
        rename = "expires_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// Lifecycle status of a situational knowledge entry: `enabled` (active during investigations),
    /// `disabled` (paused), or `pending_approval` (AI-suggested memory awaiting analyst review).
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus>,
    /// Updated list of up to 20 tags (each up to 60 bytes).
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Updated short title (maximum 200 bytes). Omit to leave it unchanged.
    #[serde(rename = "title")]
    pub title: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeUpdateAttributes {
    pub fn new() -> SecurityAgentSituationalKnowledgeUpdateAttributes {
        SecurityAgentSituationalKnowledgeUpdateAttributes {
            applicable_datasource: None,
            content: None,
            expected_version: None,
            expires_at: None,
            status: None,
            tags: None,
            title: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn applicable_datasource(mut self, value: Option<String>) -> Self {
        self.applicable_datasource = Some(value);
        self
    }

    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }

    pub fn expected_version(mut self, value: i64) -> Self {
        self.expected_version = Some(value);
        self
    }

    pub fn expires_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn status(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    ) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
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

impl Default for SecurityAgentSituationalKnowledgeUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeUpdateAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<Option<String>> = None;
                let mut content: Option<String> = None;
                let mut expected_version: Option<i64> = None;
                let mut expires_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut title: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "applicable_datasource" => {
                            applicable_datasource =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            if v.is_null() {
                                continue;
                            }
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expected_version" => {
                            if v.is_null() {
                                continue;
                            }
                            expected_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expires_at" => {
                            expires_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            if v.is_null() {
                                continue;
                            }
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SecurityAgentSituationalKnowledgeUpdateAttributes {
                    applicable_datasource,
                    content,
                    expected_version,
                    expires_at,
                    status,
                    tags,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeUpdateAttributesVisitor)
    }
}
