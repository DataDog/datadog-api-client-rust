// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Dynamic routing: notifications are sent to the Slack or Microsoft Teams channel of the team attached to the finding through its `team` tag; the team's other targets are not used. When the finding has no single `team` tag, or the team has no such channel, the fallback target is notified instead. See [Dynamic routing](<https://docs.datadoghq.com/security/notifications/rules/#dynamic-routing>) for how teams configure their channels. The aggregation window must be `0` with dynamic routing.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FindingNotificationRuleDynamicRouting {
    /// The target notified when the finding cannot be routed to a team. It accepts the same target types as `targets`. Case, incident, Jira, and Linear targets are not supported. Webhook targets are not available to organizations with HIPAA security restrictions enabled: the request returns 403. Datadog can lift the restriction on request.
    #[serde(rename = "fallback")]
    pub fallback: String,
    /// The routing mode for the notification rule: `manual` sends notifications to the configured targets, `dynamic` sends them to the team attached to the finding.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV2::model::FindingNotificationRuleRoutingMode,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FindingNotificationRuleDynamicRouting {
    pub fn new(
        fallback: String,
        mode: crate::datadogV2::model::FindingNotificationRuleRoutingMode,
    ) -> FindingNotificationRuleDynamicRouting {
        FindingNotificationRuleDynamicRouting {
            fallback,
            mode,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for FindingNotificationRuleDynamicRouting {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FindingNotificationRuleDynamicRoutingVisitor;
        impl<'a> Visitor<'a> for FindingNotificationRuleDynamicRoutingVisitor {
            type Value = FindingNotificationRuleDynamicRouting;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut fallback: Option<String> = None;
                let mut mode: Option<crate::datadogV2::model::FindingNotificationRuleRoutingMode> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "fallback" => {
                            fallback = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mode" => {
                            mode = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _mode) = mode {
                                match _mode {
                                    crate::datadogV2::model::FindingNotificationRuleRoutingMode::UnparsedObject(_mode) => {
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
                let fallback = fallback.ok_or_else(|| M::Error::missing_field("fallback"))?;
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;

                let content = FindingNotificationRuleDynamicRouting {
                    fallback,
                    mode,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FindingNotificationRuleDynamicRoutingVisitor)
    }
}
