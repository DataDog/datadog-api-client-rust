// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of an effective signal grouping strategy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyAttributes {
    /// The effective configuration applied to a strategy.
    #[serde(rename = "configuration")]
    pub configuration: Option<crate::datadogV2::model::SignalGroupingStrategyConfiguration>,
    /// An object in a strategy configuration or configuration schema.
    #[serde(rename = "configuration_schema")]
    pub configuration_schema: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// When the strategy was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// The user who created the user-defined strategy.
    #[serde(rename = "created_by")]
    pub created_by: Option<String>,
    /// The resolved strategy definition.
    #[serde(rename = "definition")]
    pub definition: crate::datadogV2::model::SignalGroupingStrategyDefinition,
    /// A description of how the strategy groups related security signals.
    #[serde(rename = "description")]
    pub description: String,
    /// A detailed description of how the strategy groups related security signals. May be empty when the short description is enough.
    #[serde(rename = "long_description")]
    pub long_description: String,
    /// The strategy name.
    #[serde(rename = "name")]
    pub name: String,
    /// The definition of a user-defined strategy, as written by the user.
    #[serde(rename = "spec")]
    pub spec: Option<crate::datadogV2::model::SignalGroupingStrategySpec>,
    /// The source of a signal grouping strategy.
    #[serde(rename = "strategy_type")]
    pub strategy_type: crate::datadogV2::model::SignalGroupingStrategyType,
    /// When the strategy was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// The user who last updated the user-defined strategy.
    #[serde(rename = "updated_by")]
    pub updated_by: Option<String>,
    /// The stored strategy version, when the strategy is user-defined.
    #[serde(rename = "version")]
    pub version: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        definition: crate::datadogV2::model::SignalGroupingStrategyDefinition,
        description: String,
        long_description: String,
        name: String,
        strategy_type: crate::datadogV2::model::SignalGroupingStrategyType,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> SignalGroupingStrategyAttributes {
        SignalGroupingStrategyAttributes {
            configuration: None,
            configuration_schema: None,
            created_at,
            created_by: None,
            definition,
            description,
            long_description,
            name,
            spec: None,
            strategy_type,
            updated_at,
            updated_by: None,
            version: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn configuration(
        mut self,
        value: crate::datadogV2::model::SignalGroupingStrategyConfiguration,
    ) -> Self {
        self.configuration = Some(value);
        self
    }

    pub fn configuration_schema(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.configuration_schema = Some(value);
        self
    }

    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn spec(mut self, value: crate::datadogV2::model::SignalGroupingStrategySpec) -> Self {
        self.spec = Some(value);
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyAttributesVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyAttributesVisitor {
            type Value = SignalGroupingStrategyAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut configuration: Option<
                    crate::datadogV2::model::SignalGroupingStrategyConfiguration,
                > = None;
                let mut configuration_schema: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut definition: Option<
                    crate::datadogV2::model::SignalGroupingStrategyDefinition,
                > = None;
                let mut description: Option<String> = None;
                let mut long_description: Option<String> = None;
                let mut name: Option<String> = None;
                let mut spec: Option<crate::datadogV2::model::SignalGroupingStrategySpec> = None;
                let mut strategy_type: Option<crate::datadogV2::model::SignalGroupingStrategyType> =
                    None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut updated_by: Option<String> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "configuration" => {
                            if v.is_null() {
                                continue;
                            }
                            configuration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "configuration_schema" => {
                            if v.is_null() {
                                continue;
                            }
                            configuration_schema =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "definition" => {
                            definition = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "long_description" => {
                            long_description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "spec" => {
                            if v.is_null() {
                                continue;
                            }
                            spec = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "strategy_type" => {
                            strategy_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _strategy_type) = strategy_type {
                                match _strategy_type {
                                    crate::datadogV2::model::SignalGroupingStrategyType::UnparsedObject(_strategy_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let definition = definition.ok_or_else(|| M::Error::missing_field("definition"))?;
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let long_description =
                    long_description.ok_or_else(|| M::Error::missing_field("long_description"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let strategy_type =
                    strategy_type.ok_or_else(|| M::Error::missing_field("strategy_type"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = SignalGroupingStrategyAttributes {
                    configuration,
                    configuration_schema,
                    created_at,
                    created_by,
                    definition,
                    description,
                    long_description,
                    name,
                    spec,
                    strategy_type,
                    updated_at,
                    updated_by,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyAttributesVisitor)
    }
}
