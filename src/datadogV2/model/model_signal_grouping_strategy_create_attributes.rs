// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of a user-defined strategy to create. `definition` is read-only, and sending it returns a 400 `invalid_field` error.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyCreateAttributes {
    /// A description of how the strategy groups related security signals. Leading and trailing spaces are removed.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The strategy name. Leading and trailing spaces are removed.
    #[serde(rename = "name")]
    pub name: String,
    /// The definition of a user-defined strategy, as written by the user.
    #[serde(rename = "spec")]
    pub spec: crate::datadogV2::model::SignalGroupingStrategySpec,
    /// The strategy type. Only `user_defined` is accepted.
    #[serde(rename = "strategy_type")]
    pub strategy_type: Option<crate::datadogV2::model::SignalGroupingUserDefinedStrategyType>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyCreateAttributes {
    pub fn new(
        name: String,
        spec: crate::datadogV2::model::SignalGroupingStrategySpec,
    ) -> SignalGroupingStrategyCreateAttributes {
        SignalGroupingStrategyCreateAttributes {
            description: None,
            name,
            spec,
            strategy_type: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn strategy_type(
        mut self,
        value: crate::datadogV2::model::SignalGroupingUserDefinedStrategyType,
    ) -> Self {
        self.strategy_type = Some(value);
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyCreateAttributesVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyCreateAttributesVisitor {
            type Value = SignalGroupingStrategyCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<String> = None;
                let mut name: Option<String> = None;
                let mut spec: Option<crate::datadogV2::model::SignalGroupingStrategySpec> = None;
                let mut strategy_type: Option<
                    crate::datadogV2::model::SignalGroupingUserDefinedStrategyType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "spec" => {
                            spec = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "strategy_type" => {
                            if v.is_null() {
                                continue;
                            }
                            strategy_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _strategy_type) = strategy_type {
                                match _strategy_type {
                                    crate::datadogV2::model::SignalGroupingUserDefinedStrategyType::UnparsedObject(_strategy_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let spec = spec.ok_or_else(|| M::Error::missing_field("spec"))?;

                let content = SignalGroupingStrategyCreateAttributes {
                    description,
                    name,
                    spec,
                    strategy_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyCreateAttributesVisitor)
    }
}
