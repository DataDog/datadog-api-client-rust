// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A Cloud SIEM signal grouping strategy selected for Bits Security Analyst.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGroupingStrategy {
    /// Behavior applied when a signal matches a grouping strategy.
    #[serde(rename = "on_match")]
    pub on_match: crate::datadogV2::model::SecurityAgentGroupingOnMatch,
    /// Identifier of the Cloud SIEM signal grouping strategy.
    #[serde(rename = "strategy_id")]
    pub strategy_id: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentGroupingStrategy {
    pub fn new(
        on_match: crate::datadogV2::model::SecurityAgentGroupingOnMatch,
        strategy_id: String,
    ) -> SecurityAgentGroupingStrategy {
        SecurityAgentGroupingStrategy {
            on_match,
            strategy_id,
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

impl<'de> Deserialize<'de> for SecurityAgentGroupingStrategy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentGroupingStrategyVisitor;
        impl<'a> Visitor<'a> for SecurityAgentGroupingStrategyVisitor {
            type Value = SecurityAgentGroupingStrategy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut on_match: Option<crate::datadogV2::model::SecurityAgentGroupingOnMatch> =
                    None;
                let mut strategy_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "on_match" => {
                            on_match = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "strategy_id" => {
                            strategy_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let on_match = on_match.ok_or_else(|| M::Error::missing_field("on_match"))?;
                let strategy_id =
                    strategy_id.ok_or_else(|| M::Error::missing_field("strategy_id"))?;

                let content = SecurityAgentGroupingStrategy {
                    on_match,
                    strategy_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentGroupingStrategyVisitor)
    }
}
