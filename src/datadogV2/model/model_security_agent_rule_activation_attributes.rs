// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Activation status and compatibility metadata for a Cloud SIEM detection rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentRuleActivationAttributes {
    /// Whether this detection rule is compatible with Bits Security Analyst.
    #[serde(rename = "compatible")]
    pub compatible: bool,
    /// Whether Bits Security Analyst investigations are enabled for this detection rule.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// Cloud SIEM rule type (for example, `log_detection` or `signal_correlation`), or an empty string when the rule type is not available.
    #[serde(rename = "rule_type")]
    pub rule_type: String,
    /// Timestamp when the activation state was last modified, or `null` if never explicitly configured.
    #[serde(
        rename = "updated_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub updated_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentRuleActivationAttributes {
    pub fn new(
        compatible: bool,
        enabled: bool,
        rule_type: String,
    ) -> SecurityAgentRuleActivationAttributes {
        SecurityAgentRuleActivationAttributes {
            compatible,
            enabled,
            rule_type,
            updated_at: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn updated_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.updated_at = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentRuleActivationAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentRuleActivationAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentRuleActivationAttributesVisitor {
            type Value = SecurityAgentRuleActivationAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut compatible: Option<bool> = None;
                let mut enabled: Option<bool> = None;
                let mut rule_type: Option<String> = None;
                let mut updated_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "compatible" => {
                            compatible = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_type" => {
                            rule_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let compatible = compatible.ok_or_else(|| M::Error::missing_field("compatible"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let rule_type = rule_type.ok_or_else(|| M::Error::missing_field("rule_type"))?;

                let content = SecurityAgentRuleActivationAttributes {
                    compatible,
                    enabled,
                    rule_type,
                    updated_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentRuleActivationAttributesVisitor)
    }
}
