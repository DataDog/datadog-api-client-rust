// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a situational knowledge entry to create (a context entry, shown as Situational Context in
/// Datadog).
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeCreateAttributes {
    /// The data source the entry is about, for example `cloudtrail`, at most 100 characters. Investigations read
    /// every enabled entry whatever this value is. An empty value, or one with leading or trailing whitespace,
    /// returns `400`. Omit it when the entry is not about one data source.
    #[serde(rename = "applicable_datasource")]
    pub applicable_datasource: Option<String>,
    /// The note Bits Security Analyst reads, at most 1000 characters. Content that another entry already has,
    /// including one awaiting review in Datadog, returns `409`.
    #[serde(rename = "content")]
    pub content: String,
    /// When the entry expires, stored in UTC. It must be in the future when creating. Omit it to never expire.
    #[serde(rename = "expiration_time")]
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The status of an entry. Bits Security Analyst reads `enabled` entries only. These operations only ever
    /// return `enabled` or `disabled`: entries awaiting review in Datadog never appear in them. An entry past its
    /// `expiration_time` keeps its status, and Bits Security Analyst no longer reads it.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    /// The tags of the entry, at most 20. Situational tags are free-form labels that keep their case: each is at
    /// most 60 characters, not empty, and without leading or trailing whitespace. Unlike skill tags, they need
    /// no `key:value` form.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// The title of the entry, at most 200 characters. An empty title, or one with leading or trailing whitespace,
    /// returns `400`.
    #[serde(rename = "title")]
    pub title: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeCreateAttributes {
    pub fn new(
        content: String,
        status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    ) -> SecurityAgentSituationalKnowledgeCreateAttributes {
        SecurityAgentSituationalKnowledgeCreateAttributes {
            applicable_datasource: None,
            content,
            expiration_time: None,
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

    pub fn expiration_time(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.expiration_time = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeCreateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeCreateAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<String> = None;
                let mut content: Option<String> = None;
                let mut expiration_time: Option<chrono::DateTime<chrono::Utc>> = None;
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
                            if v.is_null() {
                                continue;
                            }
                            applicable_datasource =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_time" => {
                            if v.is_null() {
                                continue;
                            }
                            expiration_time =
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

                let content = SecurityAgentSituationalKnowledgeCreateAttributes {
                    applicable_datasource,
                    content,
                    expiration_time,
                    status,
                    tags,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeCreateAttributesVisitor)
    }
}
