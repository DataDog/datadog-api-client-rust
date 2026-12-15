// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of the notification rule create request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateFindingNotificationRuleAttributes {
    /// How the rule groups notifications. When the window is not `0`, all new findings within the window are sent as one notification.
    #[serde(rename = "aggregation")]
    pub aggregation: crate::datadogV2::model::FindingNotificationRuleAggregation,
    /// Whether the notification rule is enabled. When `false`, the rule doesn't generate notifications. If omitted, the rule is saved as disabled.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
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

impl CreateFindingNotificationRuleAttributes {
    pub fn new(
        aggregation: crate::datadogV2::model::FindingNotificationRuleAggregation,
        name: String,
        routing: crate::datadogV2::model::FindingNotificationRuleRouting,
        rule: crate::datadogV2::model::FindingNotificationRuleScope,
    ) -> CreateFindingNotificationRuleAttributes {
        CreateFindingNotificationRuleAttributes {
            aggregation,
            enabled: None,
            name,
            routing,
            rule,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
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

impl<'de> Deserialize<'de> for CreateFindingNotificationRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CreateFindingNotificationRuleAttributesVisitor;
        impl<'a> Visitor<'a> for CreateFindingNotificationRuleAttributesVisitor {
            type Value = CreateFindingNotificationRuleAttributes;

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
                let mut enabled: Option<bool> = None;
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
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let routing = routing.ok_or_else(|| M::Error::missing_field("routing"))?;
                let rule = rule.ok_or_else(|| M::Error::missing_field("rule"))?;

                let content = CreateFindingNotificationRuleAttributes {
                    aggregation,
                    enabled,
                    name,
                    routing,
                    rule,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CreateFindingNotificationRuleAttributesVisitor)
    }
}
