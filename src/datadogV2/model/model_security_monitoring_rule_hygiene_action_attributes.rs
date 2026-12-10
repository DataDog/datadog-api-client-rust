// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the hygiene action of a rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHygieneActionAttributes {
    /// A hygiene action on a rule.
    /// - `MUTED`: overrides the rule's health status for 30 days.
    /// - `ACK`: overrides the rule's health status until the rule's detection logic changes and the rule has health data for the new version. Updates that only change the rule's name, message, tags, or notifications do not end an `ACK`.
    /// - `NO_ACTION`: clears any previous override.
    #[serde(rename = "action")]
    pub action: crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType,
    /// The ID of the user who recorded the action. Not present when the rule has no recorded action.
    #[serde(rename = "actionAuthorId")]
    pub action_author_id: Option<String>,
    /// The ID of the recorded action. Not present when the rule has no recorded action.
    #[serde(rename = "actionId")]
    pub action_id: Option<String>,
    /// The rule compatible version of the rule when the action was recorded.
    #[serde(rename = "appliesToRuleCompatibleVersion")]
    pub applies_to_rule_compatible_version: i64,
    /// The time the action was recorded, as a Unix timestamp in milliseconds. Not present when the rule has no recorded action.
    #[serde(rename = "createdAt")]
    pub created_at: Option<i64>,
    /// The note explaining the action. Empty when no note was given.
    #[serde(rename = "note")]
    pub note: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHygieneActionAttributes {
    pub fn new(
        action: crate::datadogV2::model::SecurityMonitoringRuleHygieneActionType,
        applies_to_rule_compatible_version: i64,
        note: String,
    ) -> SecurityMonitoringRuleHygieneActionAttributes {
        SecurityMonitoringRuleHygieneActionAttributes {
            action,
            action_author_id: None,
            action_id: None,
            applies_to_rule_compatible_version,
            created_at: None,
            note,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn action_author_id(mut self, value: String) -> Self {
        self.action_author_id = Some(value);
        self
    }

    pub fn action_id(mut self, value: String) -> Self {
        self.action_id = Some(value);
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHygieneActionAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHygieneActionAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHygieneActionAttributesVisitor {
            type Value = SecurityMonitoringRuleHygieneActionAttributes;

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
                let mut action_author_id: Option<String> = None;
                let mut action_id: Option<String> = None;
                let mut applies_to_rule_compatible_version: Option<i64> = None;
                let mut created_at: Option<i64> = None;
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
                        "actionAuthorId" => {
                            if v.is_null() {
                                continue;
                            }
                            action_author_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "actionId" => {
                            if v.is_null() {
                                continue;
                            }
                            action_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "appliesToRuleCompatibleVersion" => {
                            applies_to_rule_compatible_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "createdAt" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "note" => {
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
                let applies_to_rule_compatible_version = applies_to_rule_compatible_version
                    .ok_or_else(|| M::Error::missing_field("applies_to_rule_compatible_version"))?;
                let note = note.ok_or_else(|| M::Error::missing_field("note"))?;

                let content = SecurityMonitoringRuleHygieneActionAttributes {
                    action,
                    action_author_id,
                    action_id,
                    applies_to_rule_compatible_version,
                    created_at,
                    note,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHygieneActionAttributesVisitor)
    }
}
