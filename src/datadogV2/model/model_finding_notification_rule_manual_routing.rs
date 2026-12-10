// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Manual routing: notifications are sent to the configured targets.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FindingNotificationRuleManualRouting {
    /// The routing mode for the notification rule: `manual` sends notifications to the configured targets, `dynamic` sends them to the team attached to the finding.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV2::model::FindingNotificationRuleRoutingMode,
    /// The targets to notify when the routing mode is `manual`. Target types include email addresses, Slack channels, and PagerDuty services. Targets that rely on an integration only receive notifications when it is set up. Case, incident, Jira, and Linear targets are not supported; to create tickets automatically, use `CreateSecurityFindingsAutomationTicketCreationRule`. Workflow targets are not allowed when the aggregation window is not `0`. Webhook targets are not available to organizations with HIPAA security restrictions enabled: the request returns 403. Datadog can lift the restriction on request. Required when the mode is `manual`, not allowed when the mode is `dynamic`.
    #[serde(rename = "targets")]
    pub targets: Vec<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FindingNotificationRuleManualRouting {
    pub fn new(
        mode: crate::datadogV2::model::FindingNotificationRuleRoutingMode,
        targets: Vec<String>,
    ) -> FindingNotificationRuleManualRouting {
        FindingNotificationRuleManualRouting {
            mode,
            targets,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for FindingNotificationRuleManualRouting {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FindingNotificationRuleManualRoutingVisitor;
        impl<'a> Visitor<'a> for FindingNotificationRuleManualRoutingVisitor {
            type Value = FindingNotificationRuleManualRouting;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut mode: Option<crate::datadogV2::model::FindingNotificationRuleRoutingMode> =
                    None;
                let mut targets: Option<Vec<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        "targets" => {
                            targets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;
                let targets = targets.ok_or_else(|| M::Error::missing_field("targets"))?;

                let content = FindingNotificationRuleManualRouting {
                    mode,
                    targets,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FindingNotificationRuleManualRoutingVisitor)
    }
}
