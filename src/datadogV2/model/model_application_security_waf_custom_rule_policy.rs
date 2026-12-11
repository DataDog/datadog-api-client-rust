// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The settings of the WAF custom rule in a WAF policy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityWafCustomRulePolicy {
    /// Indicates whether the WAF custom rule blocks requests in this policy.
    #[serde(rename = "blocking")]
    pub blocking: Option<bool>,
    /// Indicates whether the WAF custom rule is enabled in this policy.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The identifier of an existing WAF policy. Creating a WAF custom rule with an unknown identifier returns a `404` error. Updating an existing WAF custom rule does not check the identifier.
    #[serde(rename = "policy_id")]
    pub policy_id: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityWafCustomRulePolicy {
    pub fn new(policy_id: String) -> ApplicationSecurityWafCustomRulePolicy {
        ApplicationSecurityWafCustomRulePolicy {
            blocking: None,
            enabled: None,
            policy_id,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn blocking(mut self, value: bool) -> Self {
        self.blocking = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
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

impl<'de> Deserialize<'de> for ApplicationSecurityWafCustomRulePolicy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityWafCustomRulePolicyVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityWafCustomRulePolicyVisitor {
            type Value = ApplicationSecurityWafCustomRulePolicy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut blocking: Option<bool> = None;
                let mut enabled: Option<bool> = None;
                let mut policy_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "blocking" => {
                            if v.is_null() {
                                continue;
                            }
                            blocking = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_id" => {
                            policy_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let policy_id = policy_id.ok_or_else(|| M::Error::missing_field("policy_id"))?;

                let content = ApplicationSecurityWafCustomRulePolicy {
                    blocking,
                    enabled,
                    policy_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityWafCustomRulePolicyVisitor)
    }
}
