// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The notification requirement. A responder satisfies it with at least one notification rule for `urgency` that uses `channel` and notifies within `max_delay_minutes`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyScope {
    /// The notification channel a responder must use to satisfy the configuration policy. `any` accepts every channel.
    #[serde(rename = "channel")]
    pub channel: crate::datadogV2::model::ConfigurationPolicyChannel,
    /// The maximum delay, in minutes, before the responder is notified. `0` requires an immediate notification.
    #[serde(rename = "max_delay_minutes")]
    pub max_delay_minutes: i64,
    /// The page urgency the configuration policy applies to.
    #[serde(rename = "urgency")]
    pub urgency: crate::datadogV2::model::ConfigurationPolicyUrgency,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyScope {
    pub fn new(
        channel: crate::datadogV2::model::ConfigurationPolicyChannel,
        max_delay_minutes: i64,
        urgency: crate::datadogV2::model::ConfigurationPolicyUrgency,
    ) -> ConfigurationPolicyScope {
        ConfigurationPolicyScope {
            channel,
            max_delay_minutes,
            urgency,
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

impl<'de> Deserialize<'de> for ConfigurationPolicyScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyScopeVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyScopeVisitor {
            type Value = ConfigurationPolicyScope;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut channel: Option<crate::datadogV2::model::ConfigurationPolicyChannel> = None;
                let mut max_delay_minutes: Option<i64> = None;
                let mut urgency: Option<crate::datadogV2::model::ConfigurationPolicyUrgency> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "channel" => {
                            channel = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _channel) = channel {
                                match _channel {
                                    crate::datadogV2::model::ConfigurationPolicyChannel::UnparsedObject(_channel) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "max_delay_minutes" => {
                            max_delay_minutes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "urgency" => {
                            urgency = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _urgency) = urgency {
                                match _urgency {
                                    crate::datadogV2::model::ConfigurationPolicyUrgency::UnparsedObject(_urgency) => {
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
                let channel = channel.ok_or_else(|| M::Error::missing_field("channel"))?;
                let max_delay_minutes = max_delay_minutes
                    .ok_or_else(|| M::Error::missing_field("max_delay_minutes"))?;
                let urgency = urgency.ok_or_else(|| M::Error::missing_field("urgency"))?;

                let content = ConfigurationPolicyScope {
                    channel,
                    max_delay_minutes,
                    urgency,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyScopeVisitor)
    }
}
