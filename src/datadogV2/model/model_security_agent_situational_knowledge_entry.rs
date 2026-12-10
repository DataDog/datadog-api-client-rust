// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A situational knowledge entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeEntry {
    /// The data source the entry applies to. `null` when it applies to every data source.
    #[serialize_always]
    #[serde(rename = "applicable_datasource")]
    pub applicable_datasource: Option<String>,
    /// The UUID of the user who saved this version.
    #[serde(rename = "author_uuid")]
    pub author_uuid: String,
    /// The note Bits Security Analyst reads.
    #[serde(rename = "content")]
    pub content: String,
    /// When this version was saved. Same as `modified_at`.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the entry expires. `null` when it never expires.
    #[serialize_always]
    #[serde(rename = "expiration_time")]
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The ID of the entry.
    #[serde(rename = "knowledge_id")]
    pub knowledge_id: String,
    /// An identifier of where the entry came from. `null` when not set.
    #[serialize_always]
    #[serde(rename = "knowledge_source_id")]
    pub knowledge_source_id: Option<String>,
    /// When this version was saved.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// Read-only. Where an entry Bits Security Analyst learned came from. `null` for entries saved by users and when
    /// the source cannot be resolved.
    #[serialize_always]
    #[serde(rename = "source")]
    pub source: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeSource>,
    /// The status of an entry. Bits Security Analyst reads `enabled` entries only. `pending_approval` marks an entry
    /// Bits Security Analyst suggested, which waits for review. `deleted` is only returned by the delete endpoint.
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

impl SecurityAgentSituationalKnowledgeEntry {
    pub fn new(
        applicable_datasource: Option<String>,
        author_uuid: String,
        content: String,
        created_at: chrono::DateTime<chrono::Utc>,
        expiration_time: Option<chrono::DateTime<chrono::Utc>>,
        knowledge_id: String,
        knowledge_source_id: Option<String>,
        modified_at: chrono::DateTime<chrono::Utc>,
        source: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeSource>,
        status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
        tags: Vec<String>,
        title: Option<String>,
        version: i64,
    ) -> SecurityAgentSituationalKnowledgeEntry {
        SecurityAgentSituationalKnowledgeEntry {
            applicable_datasource,
            author_uuid,
            content,
            created_at,
            expiration_time,
            knowledge_id,
            knowledge_source_id,
            modified_at,
            source,
            status,
            tags,
            title,
            version,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeEntry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeEntryVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeEntryVisitor {
            type Value = SecurityAgentSituationalKnowledgeEntry;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<Option<String>> = None;
                let mut author_uuid: Option<String> = None;
                let mut content: Option<String> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut expiration_time: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut knowledge_id: Option<String> = None;
                let mut knowledge_source_id: Option<Option<String>> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut source: Option<
                    Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeSource>,
                > = None;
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
                        "author_uuid" => {
                            author_uuid =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_time" => {
                            expiration_time =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "knowledge_id" => {
                            knowledge_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "knowledge_source_id" => {
                            knowledge_source_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let expiration_time =
                    expiration_time.ok_or_else(|| M::Error::missing_field("expiration_time"))?;
                let knowledge_id =
                    knowledge_id.ok_or_else(|| M::Error::missing_field("knowledge_id"))?;
                let knowledge_source_id = knowledge_source_id
                    .ok_or_else(|| M::Error::missing_field("knowledge_source_id"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentSituationalKnowledgeEntry {
                    applicable_datasource,
                    author_uuid,
                    content,
                    created_at,
                    expiration_time,
                    knowledge_id,
                    knowledge_source_id,
                    modified_at,
                    source,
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

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeEntryVisitor)
    }
}
