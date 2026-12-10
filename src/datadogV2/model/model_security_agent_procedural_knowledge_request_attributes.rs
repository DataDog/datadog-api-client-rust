// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The fields of a procedure to save.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentProceduralKnowledgeRequestAttributes {
    /// The steps Bits Security Analyst follows, at most 30000 Unicode code points. Must not be empty.
    #[serde(rename = "content")]
    pub content: String,
    /// The name of the procedure, at most 200 bytes, unique in the organization. Must not be blank.
    #[serde(rename = "name")]
    pub name: String,
    /// The status of a procedure. Bits Security Analyst follows `enabled` procedures only.
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus>,
    /// The signal tags the procedure applies to, at most 20, each `key:value` or `key:*` of at most 60 bytes. Omit
    /// them or send an empty list for a procedure that applies to every investigation. On update, omitted tags keep
    /// their current value.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentProceduralKnowledgeRequestAttributes {
    pub fn new(content: String, name: String) -> SecurityAgentProceduralKnowledgeRequestAttributes {
        SecurityAgentProceduralKnowledgeRequestAttributes {
            content,
            name,
            status: None,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn status(
        mut self,
        value: crate::datadogV2::model::SecurityAgentProceduralKnowledgeStatus,
    ) -> Self {
        self.status = Some(value);
        self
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

impl<'de> Deserialize<'de> for SecurityAgentProceduralKnowledgeRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentProceduralKnowledgeRequestAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentProceduralKnowledgeRequestAttributesVisitor {
            type Value = SecurityAgentProceduralKnowledgeRequestAttributes;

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
                            if v.is_null() {
                                continue;
                            }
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

                let content = SecurityAgentProceduralKnowledgeRequestAttributes {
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

        deserializer.deserialize_any(SecurityAgentProceduralKnowledgeRequestAttributesVisitor)
    }
}
