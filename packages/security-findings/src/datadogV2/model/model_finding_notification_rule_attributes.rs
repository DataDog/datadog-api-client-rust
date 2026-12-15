// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of the notification rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FindingNotificationRuleAttributes {
    /// How the rule groups notifications. When the window is not `0`, all new findings within the window are sent as one notification.
    #[serde(rename = "aggregation")]
    pub aggregation: crate::datadogV2::model::FindingNotificationRuleAggregation,
    /// The Unix timestamp in milliseconds (UTC) when the notification rule was created.
    #[serde(rename = "created_at")]
    pub created_at: i64,
    /// The user who created or last modified the notification rule.
    #[serde(rename = "created_by")]
    pub created_by: crate::datadogV2::model::FindingNotificationRuleUser,
    /// Whether the notification rule is enabled. When `false`, the rule doesn't generate notifications.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// The Unix timestamp in milliseconds (UTC) when the notification rule was last modified.
    #[serde(rename = "modified_at")]
    pub modified_at: i64,
    /// The user who created or last modified the notification rule.
    #[serde(rename = "modified_by")]
    pub modified_by: crate::datadogV2::model::FindingNotificationRuleUser,
    /// The name of the notification rule.
    #[serde(rename = "name")]
    pub name: String,
    /// The routing configuration for the notification rule: either manual routing with the targets to notify, or dynamic routing with a fallback target.
    #[serde(rename = "routing")]
    pub routing: crate::datadogV2::model::FindingNotificationRuleRouting,
    /// The findings the rule sends notifications for, by finding types and an optional search query.
    #[serde(rename = "rule")]
    pub rule: crate::datadogV2::model::FindingNotificationRuleScope,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FindingNotificationRuleAttributes {
    pub fn new(
        aggregation: crate::datadogV2::model::FindingNotificationRuleAggregation,
        created_at: i64,
        created_by: crate::datadogV2::model::FindingNotificationRuleUser,
        enabled: bool,
        modified_at: i64,
        modified_by: crate::datadogV2::model::FindingNotificationRuleUser,
        name: String,
        routing: crate::datadogV2::model::FindingNotificationRuleRouting,
        rule: crate::datadogV2::model::FindingNotificationRuleScope,
    ) -> FindingNotificationRuleAttributes {
        FindingNotificationRuleAttributes {
            aggregation,
            created_at,
            created_by,
            enabled,
            modified_at,
            modified_by,
            name,
            routing,
            rule,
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

impl<'de> Deserialize<'de> for FindingNotificationRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FindingNotificationRuleAttributesVisitor;
        impl<'a> Visitor<'a> for FindingNotificationRuleAttributesVisitor {
            type Value = FindingNotificationRuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregation: Option<
                    crate::datadogV2::model::FindingNotificationRuleAggregation,
                > = None;
                let mut created_at: Option<i64> = None;
                let mut created_by: Option<crate::datadogV2::model::FindingNotificationRuleUser> =
                    None;
                let mut enabled: Option<bool> = None;
                let mut modified_at: Option<i64> = None;
                let mut modified_by: Option<crate::datadogV2::model::FindingNotificationRuleUser> =
                    None;
                let mut name: Option<String> = None;
                let mut routing: Option<crate::datadogV2::model::FindingNotificationRuleRouting> =
                    None;
                let mut rule: Option<crate::datadogV2::model::FindingNotificationRuleScope> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregation" => {
                            aggregation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_by" => {
                            modified_by =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "routing" => {
                            routing = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _routing) = routing {
                                match _routing {
                                    crate::datadogV2::model::FindingNotificationRuleRouting::UnparsedObject(_routing) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "rule" => {
                            rule = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let aggregation =
                    aggregation.ok_or_else(|| M::Error::missing_field("aggregation"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let modified_by =
                    modified_by.ok_or_else(|| M::Error::missing_field("modified_by"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let routing = routing.ok_or_else(|| M::Error::missing_field("routing"))?;
                let rule = rule.ok_or_else(|| M::Error::missing_field("rule"))?;

                let content = FindingNotificationRuleAttributes {
                    aggregation,
                    created_at,
                    created_by,
                    enabled,
                    modified_at,
                    modified_by,
                    name,
                    routing,
                    rule,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FindingNotificationRuleAttributesVisitor)
    }
}
