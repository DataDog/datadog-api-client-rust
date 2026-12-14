// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The notification rule being created or updated, using the fields of the notification rules API.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyValidationNotificationRule {
    /// Specifies the category a notification rule will apply to
    #[serde(rename = "category")]
    pub category: crate::datadogV2::model::OnCallNotificationRuleCategory,
    /// The channel type of the notification rule being validated.
    #[serde(rename = "channel_type")]
    pub channel_type: crate::datadogV2::model::ConfigurationPolicyValidationChannelType,
    /// Minutes before the notification is sent.
    #[serde(rename = "delay_minutes")]
    pub delay_minutes: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyValidationNotificationRule {
    pub fn new(
        category: crate::datadogV2::model::OnCallNotificationRuleCategory,
        channel_type: crate::datadogV2::model::ConfigurationPolicyValidationChannelType,
        delay_minutes: i64,
    ) -> ConfigurationPolicyValidationNotificationRule {
        ConfigurationPolicyValidationNotificationRule {
            category,
            channel_type,
            delay_minutes,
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

impl<'de> Deserialize<'de> for ConfigurationPolicyValidationNotificationRule {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyValidationNotificationRuleVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyValidationNotificationRuleVisitor {
            type Value = ConfigurationPolicyValidationNotificationRule;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<crate::datadogV2::model::OnCallNotificationRuleCategory> =
                    None;
                let mut channel_type: Option<
                    crate::datadogV2::model::ConfigurationPolicyValidationChannelType,
                > = None;
                let mut delay_minutes: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "category" => {
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _category) = category {
                                match _category {
                                    crate::datadogV2::model::OnCallNotificationRuleCategory::UnparsedObject(_category) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "channel_type" => {
                            channel_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _channel_type) = channel_type {
                                match _channel_type {
                                    crate::datadogV2::model::ConfigurationPolicyValidationChannelType::UnparsedObject(_channel_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "delay_minutes" => {
                            delay_minutes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let channel_type =
                    channel_type.ok_or_else(|| M::Error::missing_field("channel_type"))?;
                let delay_minutes =
                    delay_minutes.ok_or_else(|| M::Error::missing_field("delay_minutes"))?;

                let content = ConfigurationPolicyValidationNotificationRule {
                    category,
                    channel_type,
                    delay_minutes,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyValidationNotificationRuleVisitor)
    }
}
