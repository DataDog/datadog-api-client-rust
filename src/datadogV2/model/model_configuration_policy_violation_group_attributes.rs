// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A group of violations of a configuration policy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyViolationGroupAttributes {
    /// When the violations in this group were last evaluated.
    #[serde(rename = "evaluated_at")]
    pub evaluated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The user ID or team ID the group is keyed by, depending on `group_by`.
    #[serde(rename = "group_key")]
    pub group_key: String,
    /// The team IDs (when grouped by user) or user IDs (when grouped by team) in violation.
    #[serde(rename = "group_values")]
    pub group_values: Vec<String>,
    /// The kind of resource in violation.
    #[serde(rename = "resource_type")]
    pub resource_type: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyViolationGroupAttributes {
    pub fn new(
        group_key: String,
        group_values: Vec<String>,
        resource_type: String,
    ) -> ConfigurationPolicyViolationGroupAttributes {
        ConfigurationPolicyViolationGroupAttributes {
            evaluated_at: None,
            group_key,
            group_values,
            resource_type,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn evaluated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.evaluated_at = Some(value);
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

impl<'de> Deserialize<'de> for ConfigurationPolicyViolationGroupAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyViolationGroupAttributesVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyViolationGroupAttributesVisitor {
            type Value = ConfigurationPolicyViolationGroupAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut evaluated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut group_key: Option<String> = None;
                let mut group_values: Option<Vec<String>> = None;
                let mut resource_type: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "evaluated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            evaluated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_key" => {
                            group_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_values" => {
                            group_values =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_type" => {
                            resource_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let group_key = group_key.ok_or_else(|| M::Error::missing_field("group_key"))?;
                let group_values =
                    group_values.ok_or_else(|| M::Error::missing_field("group_values"))?;
                let resource_type =
                    resource_type.ok_or_else(|| M::Error::missing_field("resource_type"))?;

                let content = ConfigurationPolicyViolationGroupAttributes {
                    evaluated_at,
                    group_key,
                    group_values,
                    resource_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyViolationGroupAttributesVisitor)
    }
}
