// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the hygiene action to record.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHygieneActionRequestAttributes {
    /// A hygiene action on a rule.
    /// - `MUTED`: overrides the rule's health status for 30 days.
    /// - `ACK`: overrides the rule's health status until the rule's detection logic changes and the rule has health data for the new version. Updates that only change the rule's name, message, tags, or notifications do not end an `ACK`.
    /// - `NO_ACTION`: clears any previous override.
    #[serde(rename = "action")]
    pub action: crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType,
    /// A note explaining the action.
    #[serde(rename = "note")]
    pub note: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHygieneActionRequestAttributes {
    pub fn new(
        action: crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType,
    ) -> SecurityMonitoringRuleHygieneActionRequestAttributes {
        SecurityMonitoringRuleHygieneActionRequestAttributes {
            action,
            note: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn note(mut self, value: String) -> Self {
        self.note = Some(value);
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHygieneActionRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHygieneActionRequestAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHygieneActionRequestAttributesVisitor {
            type Value = SecurityMonitoringRuleHygieneActionRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action: Option<
                    crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType,
                > = None;
                let mut note: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "action" => {
                            action = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _action) = action {
                                match _action {
                                    crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType::UnparsedObject(_action) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "note" => {
                            if v.is_null() {
                                continue;
                            }
                            note = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let action = action.ok_or_else(|| M::Error::missing_field("action"))?;

                let content = SecurityMonitoringRuleHygieneActionRequestAttributes {
                    action,
                    note,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHygieneActionRequestAttributesVisitor)
    }
}
