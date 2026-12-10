// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the organization's global knowledge.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGlobalKnowledgeAttributes {
    /// UUID of the user who saved this version. `null` when the organization never saved it.
    #[serialize_always]
    #[serde(rename = "author_uuid")]
    pub author_uuid: Option<String>,
    /// The document, in Markdown. Empty when the organization never saved it or cleared it.
    #[serde(rename = "content")]
    pub content: String,
    /// When this version was saved. Same as `modified_at`. `null` when the organization never saved it.
    #[serialize_always]
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// ID of the document. `null` when the organization never saved it.
    #[serialize_always]
    #[serde(rename = "knowledge_id")]
    pub knowledge_id: Option<String>,
    /// The maximum length of `content`, in bytes.
    #[serde(rename = "max_contents_length")]
    pub max_contents_length: i64,
    /// When this version was saved. `null` when the organization never saved it.
    #[serialize_always]
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The organization ID.
    #[serde(rename = "org_id")]
    pub org_id: i64,
    /// Version of the document, incremented by each change. `0` when the organization never saved it.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentGlobalKnowledgeAttributes {
    pub fn new(
        author_uuid: Option<String>,
        content: String,
        created_at: Option<chrono::DateTime<chrono::Utc>>,
        knowledge_id: Option<String>,
        max_contents_length: i64,
        modified_at: Option<chrono::DateTime<chrono::Utc>>,
        org_id: i64,
        version: i64,
    ) -> SecurityAgentGlobalKnowledgeAttributes {
        SecurityAgentGlobalKnowledgeAttributes {
            author_uuid,
            content,
            created_at,
            knowledge_id,
            max_contents_length,
            modified_at,
            org_id,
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

impl<'de> Deserialize<'de> for SecurityAgentGlobalKnowledgeAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentGlobalKnowledgeAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentGlobalKnowledgeAttributesVisitor {
            type Value = SecurityAgentGlobalKnowledgeAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author_uuid: Option<Option<String>> = None;
                let mut content: Option<String> = None;
                let mut created_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut knowledge_id: Option<Option<String>> = None;
                let mut max_contents_length: Option<i64> = None;
                let mut modified_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut org_id: Option<i64> = None;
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
                        "max_contents_length" => {
                            max_contents_length =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "org_id" => {
                            org_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let max_contents_length = max_contents_length
                    .ok_or_else(|| M::Error::missing_field("max_contents_length"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let org_id = org_id.ok_or_else(|| M::Error::missing_field("org_id"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentGlobalKnowledgeAttributes {
                    author_uuid,
                    content,
                    created_at,
                    knowledge_id,
                    max_contents_length,
                    modified_at,
                    org_id,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentGlobalKnowledgeAttributesVisitor)
    }
}
