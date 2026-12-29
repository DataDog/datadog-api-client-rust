// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a situational knowledge entry (a context entry, shown as Situational Context in Datadog).
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeAttributes {
    /// The data source the entry is about. `null` when none is set.
    #[serialize_always]
    #[serde(rename = "applicable_datasource")]
    pub applicable_datasource: Option<String>,
    /// Who saved this version: `bits` when Bits Security Analyst wrote the entry and no person has changed it since,
    /// otherwise `user`.
    #[serde(rename = "author_type")]
    pub author_type: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeAuthorType>,
    /// The UUID of the user who saved this version. `00000000-0000-0000-0000-000000000000` when Bits Security
    /// Analyst saved it (see `author_type`).
    #[serde(rename = "author_uuid")]
    pub author_uuid: String,
    /// The note Bits Security Analyst reads.
    #[serde(rename = "content")]
    pub content: String,
    /// When the entry expires. `null` when it never expires.
    #[serialize_always]
    #[serde(rename = "expiration_time")]
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Whether Bits Security Analyst learned the entry. Stays `true` after a person edits it.
    #[serde(rename = "learned_by_bits")]
    pub learned_by_bits: Option<bool>,
    /// When this version was saved.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// The status of an entry. Bits Security Analyst reads `enabled` entries only. These operations only ever
    /// return `enabled` or `disabled`: entries awaiting review in Datadog never appear in them. An entry past its
    /// `expiration_time` keeps its status, and Bits Security Analyst no longer reads it.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    /// The tags of the entry. Empty when the entry has none.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    /// The title of the entry. `null` when the entry has none.
    #[serialize_always]
    #[serde(rename = "title")]
    pub title: Option<String>,
    /// The version of the entry, incremented by each change.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeAttributes {
    pub fn new(
        applicable_datasource: Option<String>,
        author_uuid: String,
        content: String,
        expiration_time: Option<chrono::DateTime<chrono::Utc>>,
        modified_at: chrono::DateTime<chrono::Utc>,
        status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
        tags: Vec<String>,
        title: Option<String>,
        version: i64,
    ) -> SecurityAgentSituationalKnowledgeAttributes {
        SecurityAgentSituationalKnowledgeAttributes {
            applicable_datasource,
            author_type: None,
            author_uuid,
            content,
            expiration_time,
            learned_by_bits: None,
            modified_at,
            status,
            tags,
            title,
            version,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn author_type(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSituationalKnowledgeAuthorType,
    ) -> Self {
        self.author_type = Some(value);
        self
    }

    pub fn learned_by_bits(mut self, value: bool) -> Self {
        self.learned_by_bits = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<Option<String>> = None;
                let mut author_type: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeAuthorType,
                > = None;
                let mut author_uuid: Option<String> = None;
                let mut content: Option<String> = None;
                let mut expiration_time: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut learned_by_bits: Option<bool> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut title: Option<Option<String>> = None;
                let mut version: Option<i64> = None;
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
                        "author_type" => {
                            if v.is_null() {
                                continue;
                            }
                            author_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _author_type) = author_type {
                                match _author_type {
                                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeAuthorType::UnparsedObject(_author_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "author_uuid" => {
                            author_uuid =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_time" => {
                            expiration_time =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "learned_by_bits" => {
                            if v.is_null() {
                                continue;
                            }
                            learned_by_bits =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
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
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let applicable_datasource = applicable_datasource
                    .ok_or_else(|| M::Error::missing_field("applicable_datasource"))?;
                let author_uuid =
                    author_uuid.ok_or_else(|| M::Error::missing_field("author_uuid"))?;
                let content = content.ok_or_else(|| M::Error::missing_field("content"))?;
                let expiration_time =
                    expiration_time.ok_or_else(|| M::Error::missing_field("expiration_time"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentSituationalKnowledgeAttributes {
                    applicable_datasource,
                    author_type,
                    author_uuid,
                    content,
                    expiration_time,
                    learned_by_bits,
                    modified_at,
                    status,
                    tags,
                    title,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeAttributesVisitor)
    }
}
