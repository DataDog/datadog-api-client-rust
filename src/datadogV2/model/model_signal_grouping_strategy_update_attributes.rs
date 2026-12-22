// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of a user-defined strategy to update. At least one of `name`, `description` or `spec` is required. `spec` replaces the stored spec as a whole. The API rejects explicit `null` values for `strategy_type`, `name`, `description`, `spec`, `spec.related` and `spec.related.lookback`. `definition` is read-only, and sending it returns a 400 `invalid_field` error.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyUpdateAttributes {
    /// A description of how the strategy groups related security signals. Leading and trailing spaces are removed.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The strategy name. Leading and trailing spaces are removed.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The definition of a user-defined strategy, as written by the user.
    #[serde(rename = "spec")]
    pub spec: Option<crate::datadogV2::model::SignalGroupingStrategySpec>,
    /// The strategy type. Only `user_defined` is accepted.
    #[serde(rename = "strategy_type")]
    pub strategy_type: Option<crate::datadogV2::model::SignalGroupingUserDefinedStrategyType>,
    /// The current stored strategy version.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyUpdateAttributes {
    pub fn new(version: i64) -> SignalGroupingStrategyUpdateAttributes {
        SignalGroupingStrategyUpdateAttributes {
            description: None,
            name: None,
            spec: None,
            strategy_type: None,
            version,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn spec(mut self, value: crate::datadogV2::model::SignalGroupingStrategySpec) -> Self {
        self.spec = Some(value);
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyUpdateAttributesVisitor {
            type Value = SignalGroupingStrategyUpdateAttributes;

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
                let mut version: Option<i64> = None;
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
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "spec" => {
                            if v.is_null() {
                                continue;
                            }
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
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SignalGroupingStrategyUpdateAttributes {
                    description,
                    name,
                    spec,
                    strategy_type,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyUpdateAttributesVisitor)
    }
}
