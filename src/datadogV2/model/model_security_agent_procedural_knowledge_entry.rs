// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A procedure.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentProceduralKnowledgeEntry {
    /// The UUID of the user who saved this version.
    #[serde(rename = "author_uuid")]
    pub author_uuid: String,
    /// The steps Bits Security Analyst follows.
    #[serde(rename = "content")]
    pub content: String,
    /// When this version was saved. Same as `modified_at`.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// The ID of the procedure.
    #[serde(rename = "knowledge_id")]
    pub knowledge_id: String,
    /// When this version was saved.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// The name of the procedure, unique in the organization.
    #[serde(rename = "name")]
    pub name: String,
    /// The status of a saved procedure. Bits Security Analyst follows `enabled` procedures only.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentProceduralKnowledgeEntryStatus,
    /// The signal tags the procedure applies to, as `key:value` or `key:*`. Empty when the procedure applies to
    /// every investigation.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    /// The version of the procedure, incremented by each change.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentProceduralKnowledgeEntry {
    pub fn new(
        author_uuid: String,
        content: String,
        created_at: chrono::DateTime<chrono::Utc>,
        knowledge_id: String,
        modified_at: chrono::DateTime<chrono::Utc>,
        name: String,
        status: crate::datadogV2::model::SecurityAgentProceduralKnowledgeEntryStatus,
        tags: Vec<String>,
        version: i64,
    ) -> SecurityAgentProceduralKnowledgeEntry {
        SecurityAgentProceduralKnowledgeEntry {
            author_uuid,
            content,
            created_at,
            knowledge_id,
            modified_at,
            name,
            status,
            tags,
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

impl<'de> Deserialize<'de> for SecurityAgentProceduralKnowledgeEntry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentProceduralKnowledgeEntryVisitor;
        impl<'a> Visitor<'a> for SecurityAgentProceduralKnowledgeEntryVisitor {
            type Value = SecurityAgentProceduralKnowledgeEntry;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author_uuid: Option<String> = None;
                let mut content: Option<String> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut knowledge_id: Option<String> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut name: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentProceduralKnowledgeEntryStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        "knowledge_id" => {
                            knowledge_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentProceduralKnowledgeEntryStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let author_uuid =
                    author_uuid.ok_or_else(|| M::Error::missing_field("author_uuid"))?;
                let content = content.ok_or_else(|| M::Error::missing_field("content"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let knowledge_id =
                    knowledge_id.ok_or_else(|| M::Error::missing_field("knowledge_id"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentProceduralKnowledgeEntry {
                    author_uuid,
                    content,
                    created_at,
                    knowledge_id,
                    modified_at,
                    name,
                    status,
                    tags,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentProceduralKnowledgeEntryVisitor)
    }
}
