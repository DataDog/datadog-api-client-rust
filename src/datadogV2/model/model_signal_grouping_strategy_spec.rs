// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The definition of a user-defined strategy, as written by the user.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategySpec {
    /// The key parts that related security signals must share with the triggering security signal, written as key part names joined with `AND` and `OR`, such as `(user OR host) AND domain`. Operators are uppercase, and a space between two names means `AND`. `AND` takes precedence over `OR`. Parentheses nest up to 3 levels, with up to 20 terms in total. The condition must use every key part defined in `key_parts`, and no others. Use up to 1000 characters.
    #[serde(rename = "condition")]
    pub condition: String,
    /// Values extracted from security signals to group them. Each key part name must be unique.
    #[serde(rename = "key_parts")]
    pub key_parts: Vec<crate::datadogV2::model::SignalGroupingStrategySpecKeyPart>,
    /// The security signals that can join a group.
    #[serde(rename = "related")]
    pub related: crate::datadogV2::model::SignalGroupingRelatedSignals,
    /// The security signals that can start a group.
    #[serde(rename = "triggering")]
    pub triggering: crate::datadogV2::model::SignalGroupingSignalSelection,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategySpec {
    pub fn new(
        condition: String,
        key_parts: Vec<crate::datadogV2::model::SignalGroupingStrategySpecKeyPart>,
        related: crate::datadogV2::model::SignalGroupingRelatedSignals,
        triggering: crate::datadogV2::model::SignalGroupingSignalSelection,
    ) -> SignalGroupingStrategySpec {
        SignalGroupingStrategySpec {
            condition,
            key_parts,
            related,
            triggering,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for SignalGroupingStrategySpec {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategySpecVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategySpecVisitor {
            type Value = SignalGroupingStrategySpec;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut condition: Option<String> = None;
                let mut key_parts: Option<
                    Vec<crate::datadogV2::model::SignalGroupingStrategySpecKeyPart>,
                > = None;
                let mut related: Option<crate::datadogV2::model::SignalGroupingRelatedSignals> =
                    None;
                let mut triggering: Option<crate::datadogV2::model::SignalGroupingSignalSelection> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "condition" => {
                            condition = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "key_parts" => {
                            key_parts = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "related" => {
                            related = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "triggering" => {
                            triggering = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let condition = condition.ok_or_else(|| M::Error::missing_field("condition"))?;
                let key_parts = key_parts.ok_or_else(|| M::Error::missing_field("key_parts"))?;
                let related = related.ok_or_else(|| M::Error::missing_field("related"))?;
                let triggering = triggering.ok_or_else(|| M::Error::missing_field("triggering"))?;

                let content = SignalGroupingStrategySpec {
                    condition,
                    key_parts,
                    related,
                    triggering,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategySpecVisitor)
    }
}
