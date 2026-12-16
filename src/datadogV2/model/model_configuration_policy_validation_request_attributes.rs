// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The notification rule change to validate. Set `notification_rule` to validate a create, `notification_rule_id` and `notification_rule` to validate an update, or only `notification_rule_id` to validate a delete. At least one of the two is required.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyValidationRequestAttributes {
    /// The notification rule being created or updated, using the fields of the notification rules API.
    #[serde(rename = "notification_rule")]
    pub notification_rule:
        Option<crate::datadogV2::model::ConfigurationPolicyValidationNotificationRule>,
    /// The ID of the caller's notification rule being updated or deleted.
    #[serde(rename = "notification_rule_id")]
    pub notification_rule_id: Option<String>,
    /// The kind of requirement the configuration policy enforces. `notification_profile` checks responders' notification rules.
    #[serde(rename = "policy_type")]
    pub policy_type: crate::datadogV2::model::ConfigurationPolicyPolicyType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyValidationRequestAttributes {
    pub fn new(
        policy_type: crate::datadogV2::model::ConfigurationPolicyPolicyType,
    ) -> ConfigurationPolicyValidationRequestAttributes {
        ConfigurationPolicyValidationRequestAttributes {
            notification_rule: None,
            notification_rule_id: None,
            policy_type,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn notification_rule(
        mut self,
        value: crate::datadogV2::model::ConfigurationPolicyValidationNotificationRule,
    ) -> Self {
        self.notification_rule = Some(value);
        self
    }

    pub fn notification_rule_id(mut self, value: String) -> Self {
        self.notification_rule_id = Some(value);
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

impl<'de> Deserialize<'de> for ConfigurationPolicyValidationRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyValidationRequestAttributesVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyValidationRequestAttributesVisitor {
            type Value = ConfigurationPolicyValidationRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut notification_rule: Option<
                    crate::datadogV2::model::ConfigurationPolicyValidationNotificationRule,
                > = None;
                let mut notification_rule_id: Option<String> = None;
                let mut policy_type: Option<
                    crate::datadogV2::model::ConfigurationPolicyPolicyType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "notification_rule" => {
                            if v.is_null() {
                                continue;
                            }
                            notification_rule =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notification_rule_id" => {
                            if v.is_null() {
                                continue;
                            }
                            notification_rule_id =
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let policy_type =
                    policy_type.ok_or_else(|| M::Error::missing_field("policy_type"))?;

                let content = ConfigurationPolicyValidationRequestAttributes {
                    notification_rule,
                    notification_rule_id,
                    policy_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyValidationRequestAttributesVisitor)
    }
}
