// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for creating a guidance entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGuidanceCreateAttributes {
    /// Guidance instructions or playbook content (maximum 30,000 Unicode characters).
    #[serde(rename = "content")]
    pub content: String,
    /// Unique name of the guidance entry (maximum 200 bytes).
    #[serde(rename = "name")]
    pub name: String,
    /// Status of a guidance entry (`enabled` or `disabled`).
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::SecurityAgentGuidanceStatus>,
    /// Optional signal-tag scopes (`key:value` or `key:*`, up to 20 tags, 60 bytes each), stored in lowercase. Omit or pass an empty array for unscoped guidance (maximum 5 enabled unscoped entries per organization).
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentGuidanceCreateAttributes {
    pub fn new(content: String, name: String) -> SecurityAgentGuidanceCreateAttributes {
        SecurityAgentGuidanceCreateAttributes {
            content,
            name,
            status: None,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn status(mut self, value: crate::datadogV2::model::SecurityAgentGuidanceStatus) -> Self {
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

impl<'de> Deserialize<'de> for SecurityAgentGuidanceCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentGuidanceCreateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentGuidanceCreateAttributesVisitor {
            type Value = SecurityAgentGuidanceCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut content: Option<String> = None;
                let mut name: Option<String> = None;
                let mut status: Option<crate::datadogV2::model::SecurityAgentGuidanceStatus> = None;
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
                                    crate::datadogV2::model::SecurityAgentGuidanceStatus::UnparsedObject(_status) => {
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

                let content = SecurityAgentGuidanceCreateAttributes {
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

        deserializer.deserialize_any(SecurityAgentGuidanceCreateAttributesVisitor)
    }
}
