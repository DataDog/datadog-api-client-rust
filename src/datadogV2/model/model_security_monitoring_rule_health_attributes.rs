// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the health detail of a rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHealthAttributes {
    /// The note of the hygiene action that overrides the status, or `null` if no action overrides it.
    #[serialize_always]
    #[serde(rename = "actionNote")]
    pub action_note: Option<String>,
    /// The presence of each field the rule's queries rely on.
    #[serde(rename = "fieldPresence")]
    pub field_presence: Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresence>,
    /// The time the rule health was last evaluated, as a Unix timestamp in milliseconds.
    #[serde(rename = "lastEvaluatedAt")]
    pub last_evaluated_at: i64,
    /// The detection rule's compatible version that the health data was computed for: the version of
    /// the rule at which its detection logic last changed. Updates that only change the rule's name,
    /// message, tags, or notifications do not change this value.
    #[serde(rename = "ruleCompatibleVersion")]
    pub rule_compatible_version: i64,
    /// The ID of the detection rule.
    #[serde(rename = "ruleId")]
    pub rule_id: String,
    /// The health status of a rule.
    /// - `UNSUPPORTED`: the rule has no health data.
    /// - `MONITORING`: no issue was found with the fields the rule relies on.
    /// - `NEEDS_ATTENTION`: one or more fields the rule relies on show an issue.
    /// - `MUTED`: a `MUTED` hygiene action overrides the status, for 30 days.
    /// - `ACK`: an `ACK` hygiene action overrides the status, until the rule's detection logic changes and the rule has health data for the new version. Updates that only change the rule's name, message, tags, or notifications do not end an `ACK`.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityMonitoringRuleHealthStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHealthAttributes {
    pub fn new(
        action_note: Option<String>,
        field_presence: Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresence>,
        last_evaluated_at: i64,
        rule_compatible_version: i64,
        rule_id: String,
        status: crate::datadogV2::model::SecurityMonitoringRuleHealthStatus,
    ) -> SecurityMonitoringRuleHealthAttributes {
        SecurityMonitoringRuleHealthAttributes {
            action_note,
            field_presence,
            last_evaluated_at,
            rule_compatible_version,
            rule_id,
            status,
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHealthAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHealthAttributesVisitor {
            type Value = SecurityMonitoringRuleHealthAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action_note: Option<Option<String>> = None;
                let mut field_presence: Option<
                    Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresence>,
                > = None;
                let mut last_evaluated_at: Option<i64> = None;
                let mut rule_compatible_version: Option<i64> = None;
                let mut rule_id: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityMonitoringRuleHealthStatus,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "actionNote" => {
                            action_note =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fieldPresence" => {
                            field_presence =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastEvaluatedAt" => {
                            last_evaluated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ruleCompatibleVersion" => {
                            rule_compatible_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ruleId" => {
                            rule_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityMonitoringRuleHealthStatus::UnparsedObject(_status) => {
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
                let action_note =
                    action_note.ok_or_else(|| M::Error::missing_field("action_note"))?;
                let field_presence =
                    field_presence.ok_or_else(|| M::Error::missing_field("field_presence"))?;
                let last_evaluated_at = last_evaluated_at
                    .ok_or_else(|| M::Error::missing_field("last_evaluated_at"))?;
                let rule_compatible_version = rule_compatible_version
                    .ok_or_else(|| M::Error::missing_field("rule_compatible_version"))?;
                let rule_id = rule_id.ok_or_else(|| M::Error::missing_field("rule_id"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = SecurityMonitoringRuleHealthAttributes {
                    action_note,
                    field_presence,
                    last_evaluated_at,
                    rule_compatible_version,
                    rule_id,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHealthAttributesVisitor)
    }
}
