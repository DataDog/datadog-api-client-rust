// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The resolved strategy definition.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyDefinition {
    /// Values extracted from a matching security signal for the query template.
    #[serde(rename = "key_parts")]
    pub key_parts: Vec<crate::datadogV2::model::SignalGroupingStrategyKeyPart>,
    /// The period, in seconds, used to search for related security signals.
    #[serde(rename = "lookback")]
    pub lookback: i64,
    /// The Event Platform expression used to match a triggering security signal.
    #[serde(rename = "matching_expression")]
    pub matching_expression: String,
    /// The Event Platform query template used to find related security signals.
    #[serde(rename = "query_template")]
    pub query_template: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyDefinition {
    pub fn new(
        key_parts: Vec<crate::datadogV2::model::SignalGroupingStrategyKeyPart>,
        lookback: i64,
        matching_expression: String,
        query_template: String,
    ) -> SignalGroupingStrategyDefinition {
        SignalGroupingStrategyDefinition {
            key_parts,
            lookback,
            matching_expression,
            query_template,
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyDefinitionVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyDefinitionVisitor {
            type Value = SignalGroupingStrategyDefinition;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut key_parts: Option<
                    Vec<crate::datadogV2::model::SignalGroupingStrategyKeyPart>,
                > = None;
                let mut lookback: Option<i64> = None;
                let mut matching_expression: Option<String> = None;
                let mut query_template: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "key_parts" => {
                            key_parts = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lookback" => {
                            lookback = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "matching_expression" => {
                            matching_expression =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_template" => {
                            query_template =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let key_parts = key_parts.ok_or_else(|| M::Error::missing_field("key_parts"))?;
                let lookback = lookback.ok_or_else(|| M::Error::missing_field("lookback"))?;
                let matching_expression = matching_expression
                    .ok_or_else(|| M::Error::missing_field("matching_expression"))?;
                let query_template =
                    query_template.ok_or_else(|| M::Error::missing_field("query_template"))?;

                let content = SignalGroupingStrategyDefinition {
                    key_parts,
                    lookback,
                    matching_expression,
                    query_template,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyDefinitionVisitor)
    }
}
