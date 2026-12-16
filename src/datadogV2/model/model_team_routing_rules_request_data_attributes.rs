// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Represents the attributes of a request to update or create team routing rules.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamRoutingRulesRequestDataAttributes {
    /// A list of routing rule items that define how incoming Pages should be handled.
    #[serde(rename = "rules")]
    pub rules: Option<Vec<crate::datadogV2::model::TeamRoutingRulesRequestRule>>,
    /// Transformations to apply to every Page routed to this team. These transformations are part of the entry-point rule, which runs before the configured routing rules, and are limited to five per rule.
    #[serde(rename = "transformations")]
    pub transformations: Option<Vec<crate::datadogV2::model::RoutingRuleTransformation>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TeamRoutingRulesRequestDataAttributes {
    pub fn new() -> TeamRoutingRulesRequestDataAttributes {
        TeamRoutingRulesRequestDataAttributes {
            rules: None,
            transformations: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn rules(
        mut self,
        value: Vec<crate::datadogV2::model::TeamRoutingRulesRequestRule>,
    ) -> Self {
        self.rules = Some(value);
        self
    }

    pub fn transformations(
        mut self,
        value: Vec<crate::datadogV2::model::RoutingRuleTransformation>,
    ) -> Self {
        self.transformations = Some(value);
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

impl Default for TeamRoutingRulesRequestDataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for TeamRoutingRulesRequestDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TeamRoutingRulesRequestDataAttributesVisitor;
        impl<'a> Visitor<'a> for TeamRoutingRulesRequestDataAttributesVisitor {
            type Value = TeamRoutingRulesRequestDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut rules: Option<Vec<crate::datadogV2::model::TeamRoutingRulesRequestRule>> =
                    None;
                let mut transformations: Option<
                    Vec<crate::datadogV2::model::RoutingRuleTransformation>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "rules" => {
                            if v.is_null() {
                                continue;
                            }
                            rules = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "transformations" => {
                            if v.is_null() {
                                continue;
                            }
                            transformations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = TeamRoutingRulesRequestDataAttributes {
                    rules,
                    transformations,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TeamRoutingRulesRequestDataAttributesVisitor)
    }
}
