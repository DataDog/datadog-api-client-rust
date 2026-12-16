// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Use dynamic recipients to route notifications to the owners of the team or service
/// tagged on the monitor alert, instead of a fixed list of recipients.
/// Cannot be used with `recipients` or `conditional_recipients`, or with an enabled `bundle_config`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonitorNotificationRuleDynamicRecipients {
    /// The notification channel types to route to. When omitted, notifications are routed to all channel types,
    /// including channel types set up later, and the response lists every channel type.
    /// Each channel type added to a rule must already be set up for the organization.
    #[serde(rename = "channel_types")]
    pub channel_types:
        Option<Vec<crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsChannelType>>,
    /// A list of recipients to notify. Uses the same format as the monitor `message` field. Must not start with an '@'. Cannot be used with `conditional_recipients` or `dynamic_recipients`.
    #[serde(rename = "fallback_recipients")]
    pub fallback_recipients: Vec<String>,
    /// How owners are resolved: `team` routes to the teams in the alert's `team` tag,
    /// and `service` routes to the owners of the service in the alert's `service` tag.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MonitorNotificationRuleDynamicRecipients {
    pub fn new(
        fallback_recipients: Vec<String>,
        type_: crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsType,
    ) -> MonitorNotificationRuleDynamicRecipients {
        MonitorNotificationRuleDynamicRecipients {
            channel_types: None,
            fallback_recipients,
            type_,
            _unparsed: false,
        }
    }

    pub fn channel_types(
        mut self,
        value: Vec<crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsChannelType>,
    ) -> Self {
        self.channel_types = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for MonitorNotificationRuleDynamicRecipients {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MonitorNotificationRuleDynamicRecipientsVisitor;
        impl<'a> Visitor<'a> for MonitorNotificationRuleDynamicRecipientsVisitor {
            type Value = MonitorNotificationRuleDynamicRecipients;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut channel_types: Option<Vec<crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsChannelType>> = None;
                let mut fallback_recipients: Option<Vec<String>> = None;
                let mut type_: Option<
                    crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "channel_types" => {
                            if v.is_null() {
                                continue;
                            }
                            channel_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fallback_recipients" => {
                            fallback_recipients =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::MonitorNotificationRuleDynamicRecipientsType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let fallback_recipients = fallback_recipients
                    .ok_or_else(|| M::Error::missing_field("fallback_recipients"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = MonitorNotificationRuleDynamicRecipients {
                    channel_types,
                    fallback_recipients,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MonitorNotificationRuleDynamicRecipientsVisitor)
    }
}
