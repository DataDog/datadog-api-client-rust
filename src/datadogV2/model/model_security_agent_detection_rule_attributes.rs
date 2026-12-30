// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A detection rule's Bits Security Analyst setting.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentDetectionRuleAttributes {
    /// Whether Bits Security Analyst can investigate the rule's signals. Only an eligible rule can be turned
    /// on. Eligibility can change, for example when the rule is disabled.
    #[serde(rename = "eligible")]
    pub eligible: bool,
    /// Whether Bits Security Analyst is turned on for the rule, as its toggle in the settings shows: `false`
    /// when the toggle was never set. A rule whose toggle was never set can still be investigated. Send
    /// `false` to make sure it is not.
    /// Turning Bits Security Analyst off for the organization turns every rule off. Turning it on turns on
    /// most eligible rules of medium severity or higher; list the rules to see which ones are on.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// The name of the detection rule.
    #[serde(rename = "name")]
    pub name: String,
    /// The rule's distinct severities, highest first. Known values: `critical`, `high`, `medium`, `low`,
    /// `info`.
    #[serde(rename = "severities")]
    pub severities: Vec<String>,
    /// The log sources the rule's metadata names. Empty when it names none.
    #[serde(rename = "sources")]
    pub sources: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentDetectionRuleAttributes {
    pub fn new(
        eligible: bool,
        enabled: bool,
        name: String,
        severities: Vec<String>,
        sources: Vec<String>,
    ) -> SecurityAgentDetectionRuleAttributes {
        SecurityAgentDetectionRuleAttributes {
            eligible,
            enabled,
            name,
            severities,
            sources,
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

impl<'de> Deserialize<'de> for SecurityAgentDetectionRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentDetectionRuleAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentDetectionRuleAttributesVisitor {
            type Value = SecurityAgentDetectionRuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut eligible: Option<bool> = None;
                let mut enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut severities: Option<Vec<String>> = None;
                let mut sources: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "eligible" => {
                            eligible = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "severities" => {
                            severities = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sources" => {
                            sources = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let eligible = eligible.ok_or_else(|| M::Error::missing_field("eligible"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let severities = severities.ok_or_else(|| M::Error::missing_field("severities"))?;
                let sources = sources.ok_or_else(|| M::Error::missing_field("sources"))?;

                let content = SecurityAgentDetectionRuleAttributes {
                    eligible,
                    enabled,
                    name,
                    severities,
                    sources,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentDetectionRuleAttributesVisitor)
    }
}
