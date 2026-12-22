// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The effective strategy configuration and the schema that validates it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyConfigurationAttributes {
    /// An object in a strategy configuration or configuration schema.
    #[serde(rename = "configuration_schema")]
    pub configuration_schema: std::collections::BTreeMap<String, serde_json::Value>,
    /// When the stored configuration was created.
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The user who created the stored configuration.
    #[serde(rename = "created_by")]
    pub created_by: Option<String>,
    /// Whether the strategy uses its default configuration values.
    #[serde(rename = "default")]
    pub default: bool,
    /// When the stored configuration was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The user who last updated the stored configuration.
    #[serde(rename = "updated_by")]
    pub updated_by: Option<String>,
    /// An object in a strategy configuration or configuration schema.
    #[serde(rename = "values")]
    pub values: std::collections::BTreeMap<String, serde_json::Value>,
    /// The stored configuration version, when an organization has customized the strategy.
    #[serde(rename = "version")]
    pub version: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyConfigurationAttributes {
    pub fn new(
        configuration_schema: std::collections::BTreeMap<String, serde_json::Value>,
        default: bool,
        values: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> SignalGroupingStrategyConfigurationAttributes {
        SignalGroupingStrategyConfigurationAttributes {
            configuration_schema,
            created_at: None,
            created_by: None,
            default,
            updated_at: None,
            updated_by: None,
            values,
            version: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn updated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn updated_by(mut self, value: String) -> Self {
        self.updated_by = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyConfigurationAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyConfigurationAttributesVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyConfigurationAttributesVisitor {
            type Value = SignalGroupingStrategyConfigurationAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut configuration_schema: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut default: Option<bool> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut updated_by: Option<String> = None;
                let mut values: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "configuration_schema" => {
                            configuration_schema =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "default" => {
                            default = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "values" => {
                            values = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            if v.is_null() {
                                continue;
                            }
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let configuration_schema = configuration_schema
                    .ok_or_else(|| M::Error::missing_field("configuration_schema"))?;
                let default = default.ok_or_else(|| M::Error::missing_field("default"))?;
                let values = values.ok_or_else(|| M::Error::missing_field("values"))?;

                let content = SignalGroupingStrategyConfigurationAttributes {
                    configuration_schema,
                    created_at,
                    created_by,
                    default,
                    updated_at,
                    updated_by,
                    values,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyConfigurationAttributesVisitor)
    }
}
