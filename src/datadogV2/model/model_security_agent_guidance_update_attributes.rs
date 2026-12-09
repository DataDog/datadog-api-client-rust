// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for partially updating a guidance entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGuidanceUpdateAttributes {
    /// Updated guidance instructions or playbook content (maximum 30,000 Unicode characters).
    #[serde(rename = "content")]
    pub content: Option<String>,
    /// Optional version number for optimistic locking. Returns `409 Conflict` if the entry changed.
    #[serde(rename = "expected_version")]
    pub expected_version: Option<i64>,
    /// Updated unique name of the guidance entry (maximum 200 bytes).
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Status of a guidance entry (`enabled` or `disabled`).
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::SecurityAgentGuidanceStatus>,
    /// Updated signal-tag scopes (`key:value` or `key:*`, up to 20 tags, 60 bytes each), stored in lowercase.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentGuidanceUpdateAttributes {
    pub fn new() -> SecurityAgentGuidanceUpdateAttributes {
        SecurityAgentGuidanceUpdateAttributes {
            content: None,
            expected_version: None,
            name: None,
            status: None,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }

    pub fn expected_version(mut self, value: i64) -> Self {
        self.expected_version = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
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

impl Default for SecurityAgentGuidanceUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityAgentGuidanceUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentGuidanceUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentGuidanceUpdateAttributesVisitor {
            type Value = SecurityAgentGuidanceUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut content: Option<String> = None;
                let mut expected_version: Option<i64> = None;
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
                            if v.is_null() {
                                continue;
                            }
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expected_version" => {
                            if v.is_null() {
                                continue;
                            }
                            expected_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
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

                let content = SecurityAgentGuidanceUpdateAttributes {
                    content,
                    expected_version,
                    name,
                    status,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentGuidanceUpdateAttributesVisitor)
    }
}
