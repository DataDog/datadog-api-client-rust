// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The fields of a situational knowledge entry to save.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeRequestAttributes {
    /// The data source the entry applies to, at most 100 bytes. Omit it for every data source.
    #[serde(rename = "applicable_datasource")]
    pub applicable_datasource: Option<String>,
    /// Approve a `pending_approval` entry. Requires `status` `enabled` and `expected_version`.
    #[serde(rename = "approve")]
    pub approve: Option<bool>,
    /// The note Bits Security Analyst reads, at most 1000 bytes. Must not be empty.
    #[serde(rename = "content")]
    pub content: String,
    /// The version of the entry the caller reviewed. When set, the request fails with `409` if the entry changed
    /// since. Required to edit or approve a `pending_approval` entry.
    #[serde(rename = "expected_version")]
    pub expected_version: Option<i64>,
    /// When the entry expires, in UTC. A new entry's expiration must be in the future. Omit it for an entry that
    /// never expires.
    #[serde(rename = "expiration_time")]
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    /// An identifier of where the entry came from, at most 100 bytes.
    #[serde(rename = "knowledge_source_id")]
    pub knowledge_source_id: Option<String>,
    /// A status other than `deleted`. To save: a new entry must be `enabled` or `disabled`, and `pending_approval`
    /// is only accepted when updating an entry that is already pending.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeNonDeletedStatus,
    /// The tags of the entry, at most 20 of at most 60 bytes each.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// The title of the entry, at most 200 bytes. A blank title is saved as none.
    #[serde(rename = "title")]
    pub title: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeRequestAttributes {
    pub fn new(
        content: String,
        status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeNonDeletedStatus,
    ) -> SecurityAgentSituationalKnowledgeRequestAttributes {
        SecurityAgentSituationalKnowledgeRequestAttributes {
            applicable_datasource: None,
            approve: None,
            content,
            expected_version: None,
            expiration_time: None,
            knowledge_source_id: None,
            status,
            tags: None,
            title: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn applicable_datasource(mut self, value: String) -> Self {
        self.applicable_datasource = Some(value);
        self
    }

    pub fn approve(mut self, value: bool) -> Self {
        self.approve = Some(value);
        self
    }

    pub fn expected_version(mut self, value: i64) -> Self {
        self.expected_version = Some(value);
        self
    }

    pub fn expiration_time(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.expiration_time = Some(value);
        self
    }

    pub fn knowledge_source_id(mut self, value: String) -> Self {
        self.knowledge_source_id = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeRequestAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeRequestAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<String> = None;
                let mut approve: Option<bool> = None;
                let mut content: Option<String> = None;
                let mut expected_version: Option<i64> = None;
                let mut expiration_time: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut knowledge_source_id: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeNonDeletedStatus,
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
                            if v.is_null() {
                                continue;
                            }
                            applicable_datasource =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "approve" => {
                            if v.is_null() {
                                continue;
                            }
                            approve = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expected_version" => {
                            if v.is_null() {
                                continue;
                            }
                            expected_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_time" => {
                            if v.is_null() {
                                continue;
                            }
                            expiration_time =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "knowledge_source_id" => {
                            if v.is_null() {
                                continue;
                            }
                            knowledge_source_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeNonDeletedStatus::UnparsedObject(_status) => {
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
                let content = content.ok_or_else(|| M::Error::missing_field("content"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = SecurityAgentSituationalKnowledgeRequestAttributes {
                    applicable_datasource,
                    approve,
                    content,
                    expected_version,
                    expiration_time,
                    knowledge_source_id,
                    status,
                    tags,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeRequestAttributesVisitor)
    }
}
