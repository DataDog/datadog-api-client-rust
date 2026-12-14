// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a configuration policy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyAttributes {
    /// The share of responders the policy applies to who comply with it, from `0` to `1`, as of the last evaluation. Policies that have not been evaluated yet report `1`.
    #[serde(rename = "compliance_score")]
    pub compliance_score: f64,
    /// Whether the configuration policy is evaluated.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// Whether the configuration policy blocks notification rule changes that would break it. When `false`, the policy only warns.
    #[serde(rename = "enforced")]
    pub enforced: bool,
    /// When responders were last evaluated against the configuration policy.
    #[serde(rename = "evaluated_at")]
    pub evaluated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The kind of requirement the configuration policy enforces. `notification_profile` checks responders' notification rules.
    #[serde(rename = "policy_type")]
    pub policy_type: crate::datadogV2::model::ConfigurationPolicyPolicyType,
    /// The notification requirement. A responder satisfies it with at least one notification rule for `urgency` that uses `channel` and notifies within `max_delay_minutes`.
    #[serde(rename = "scope")]
    pub scope: crate::datadogV2::model::ConfigurationPolicyScope,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyAttributes {
    pub fn new(
        compliance_score: f64,
        enabled: bool,
        enforced: bool,
        policy_type: crate::datadogV2::model::ConfigurationPolicyPolicyType,
        scope: crate::datadogV2::model::ConfigurationPolicyScope,
    ) -> ConfigurationPolicyAttributes {
        ConfigurationPolicyAttributes {
            compliance_score,
            enabled,
            enforced,
            evaluated_at: None,
            policy_type,
            scope,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn evaluated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.evaluated_at = Some(value);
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

impl<'de> Deserialize<'de> for ConfigurationPolicyAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyAttributesVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyAttributesVisitor {
            type Value = ConfigurationPolicyAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut compliance_score: Option<f64> = None;
                let mut enabled: Option<bool> = None;
                let mut enforced: Option<bool> = None;
                let mut evaluated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut policy_type: Option<
                    crate::datadogV2::model::ConfigurationPolicyPolicyType,
                > = None;
                let mut scope: Option<crate::datadogV2::model::ConfigurationPolicyScope> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "compliance_score" => {
                            compliance_score =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enforced" => {
                            enforced = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "evaluated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            evaluated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_type" => {
                            policy_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _policy_type) = policy_type {
                                match _policy_type {
                                    crate::datadogV2::model::ConfigurationPolicyPolicyType::UnparsedObject(_policy_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "scope" => {
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let compliance_score =
                    compliance_score.ok_or_else(|| M::Error::missing_field("compliance_score"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let enforced = enforced.ok_or_else(|| M::Error::missing_field("enforced"))?;
                let policy_type =
                    policy_type.ok_or_else(|| M::Error::missing_field("policy_type"))?;
                let scope = scope.ok_or_else(|| M::Error::missing_field("scope"))?;

                let content = ConfigurationPolicyAttributes {
                    compliance_score,
                    enabled,
                    enforced,
                    evaluated_at,
                    policy_type,
                    scope,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyAttributesVisitor)
    }
}
