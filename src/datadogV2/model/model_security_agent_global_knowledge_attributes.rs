// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the global knowledge, shown as General Org Context in Datadog.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGlobalKnowledgeAttributes {
    /// The UUID of the user who saved this version. `null` when the organization never saved one.
    #[serialize_always]
    #[serde(rename = "author_uuid")]
    pub author_uuid: Option<String>,
    /// The document Bits Security Analyst reads. Empty when the organization never saved one.
    #[serde(rename = "content")]
    pub content: String,
    /// When this version was saved. `null` when the organization never saved one.
    #[serialize_always]
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The version of the document, incremented by each change. Saving the current content again does not change
    /// it. `0` when the organization never saved one.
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
        modified_at: Option<chrono::DateTime<chrono::Utc>>,
        version: i64,
    ) -> SecurityAgentGlobalKnowledgeAttributes {
        SecurityAgentGlobalKnowledgeAttributes {
            author_uuid,
            content,
            modified_at,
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
                let mut modified_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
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
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentGlobalKnowledgeAttributes {
                    author_uuid,
                    content,
                    modified_at,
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
