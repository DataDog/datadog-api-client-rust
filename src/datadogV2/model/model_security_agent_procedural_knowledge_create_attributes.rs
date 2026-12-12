// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a procedure to create, also called a playbook.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentProceduralKnowledgeCreateAttributes {
    /// The steps Bits Security Analyst follows, at most 30000 characters. NUL characters return `400`.
    #[serde(rename = "content")]
    pub content: String,
    /// The name of the procedure, at most 200 characters, unique in the organization. An empty name, or one with
    /// leading or trailing whitespace, returns `400`.
    #[serde(rename = "name")]
    pub name: String,
    /// The status of a procedure. Bits Security Analyst follows `enabled` procedures only. These operations only
    /// ever return `enabled` or `disabled`: entries awaiting review in Datadog never appear in them.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus,
    /// The signal tags the procedure applies to, at most 20, each `key:value` or `key:*` of at most 60 characters.
    /// Unlike situational tags, which are free-form and keep their case, procedure tags must be lowercase: a tag
    /// with an uppercase letter returns `400`, including a non-ASCII one such as `É`, which the pattern does not
    /// check. Tags with leading or trailing whitespace return `400`. Omit tags for a procedure that applies to
    /// every investigation.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentProceduralKnowledgeCreateAttributes {
    pub fn new(
        content: String,
        name: String,
        status: crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus,
    ) -> SecurityAgentProceduralKnowledgeCreateAttributes {
        SecurityAgentProceduralKnowledgeCreateAttributes {
            content,
            name,
            status,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentProceduralKnowledgeCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentProceduralKnowledgeCreateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentProceduralKnowledgeCreateAttributesVisitor {
            type Value = SecurityAgentProceduralKnowledgeCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut content: Option<String> = None;
                let mut name: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus::UnparsedObject(_status) => {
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let content = content.ok_or_else(|| M::Error::missing_field("content"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = SecurityAgentProceduralKnowledgeCreateAttributes {
                    content,
                    name,
                    status,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentProceduralKnowledgeCreateAttributesVisitor)
    }
}
