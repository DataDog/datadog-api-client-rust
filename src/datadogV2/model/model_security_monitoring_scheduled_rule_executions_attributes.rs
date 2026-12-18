// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Execution details for the scheduled rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringScheduledRuleExecutionsAttributes {
    /// The current compatible version of the rule, as returned in `compatibleVersion` by `GET /api/v2/security_monitoring/rules/{rule_id}`. Updates that only change the name, message, tags, or notifications do not change this value.
    #[serde(rename = "currentRuleCompatibleVersion")]
    pub current_rule_compatible_version: i64,
    /// Recorded execution outcomes on the current compatible version for today and the previous 13 UTC dates.
    #[serde(rename = "executionCount")]
    pub execution_count: crate::datadogV2::model::SecurityMonitoringScheduledRuleExecutionCount,
    /// Up to 100 failures across compatible versions, newest first. Empty if no failure history is available.
    #[serde(rename = "failedExecutions")]
    pub failed_executions:
        Vec<crate::datadogV2::model::SecurityMonitoringScheduledRuleFailedExecution>,
    /// The time of the most recent completed execution on the current compatible version, in milliseconds since the Unix epoch. Null if none is recorded.
    #[serialize_always]
    #[serde(rename = "lastExecutionAt")]
    pub last_execution_at: Option<i64>,
    /// The most recent completed execution's status on the current compatible version. Null if no execution is recorded for that version.
    #[serialize_always]
    #[serde(rename = "lastStatus")]
    pub last_status: Option<crate::datadogV2::model::SecurityMonitoringScheduledRuleLastStatus>,
    /// The time of the most recent execution recorded as successful on the current compatible version, in milliseconds since the Unix epoch. Null if none is recorded.
    #[serialize_always]
    #[serde(rename = "lastSucceededAt")]
    pub last_succeeded_at: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringScheduledRuleExecutionsAttributes {
    pub fn new(
        current_rule_compatible_version: i64,
        execution_count: crate::datadogV2::model::SecurityMonitoringScheduledRuleExecutionCount,
        failed_executions: Vec<
            crate::datadogV2::model::SecurityMonitoringScheduledRuleFailedExecution,
        >,
        last_execution_at: Option<i64>,
        last_status: Option<crate::datadogV2::model::SecurityMonitoringScheduledRuleLastStatus>,
        last_succeeded_at: Option<i64>,
    ) -> SecurityMonitoringScheduledRuleExecutionsAttributes {
        SecurityMonitoringScheduledRuleExecutionsAttributes {
            current_rule_compatible_version,
            execution_count,
            failed_executions,
            last_execution_at,
            last_status,
            last_succeeded_at,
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

impl<'de> Deserialize<'de> for SecurityMonitoringScheduledRuleExecutionsAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringScheduledRuleExecutionsAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringScheduledRuleExecutionsAttributesVisitor {
            type Value = SecurityMonitoringScheduledRuleExecutionsAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut current_rule_compatible_version: Option<i64> = None;
                let mut execution_count: Option<
                    crate::datadogV2::model::SecurityMonitoringScheduledRuleExecutionCount,
                > = None;
                let mut failed_executions: Option<
                    Vec<crate::datadogV2::model::SecurityMonitoringScheduledRuleFailedExecution>,
                > = None;
                let mut last_execution_at: Option<Option<i64>> = None;
                let mut last_status: Option<
                    Option<crate::datadogV2::model::SecurityMonitoringScheduledRuleLastStatus>,
                > = None;
                let mut last_succeeded_at: Option<Option<i64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "currentRuleCompatibleVersion" => {
                            current_rule_compatible_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "executionCount" => {
                            execution_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "failedExecutions" => {
                            failed_executions =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastExecutionAt" => {
                            last_execution_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastStatus" => {
                            last_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _last_status) = last_status {
                                match _last_status {
                                    Some(crate::datadogV2::model::SecurityMonitoringScheduledRuleLastStatus::UnparsedObject(_last_status)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "lastSucceededAt" => {
                            last_succeeded_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let current_rule_compatible_version = current_rule_compatible_version
                    .ok_or_else(|| M::Error::missing_field("current_rule_compatible_version"))?;
                let execution_count =
                    execution_count.ok_or_else(|| M::Error::missing_field("execution_count"))?;
                let failed_executions = failed_executions
                    .ok_or_else(|| M::Error::missing_field("failed_executions"))?;
                let last_execution_at = last_execution_at
                    .ok_or_else(|| M::Error::missing_field("last_execution_at"))?;
                let last_status =
                    last_status.ok_or_else(|| M::Error::missing_field("last_status"))?;
                let last_succeeded_at = last_succeeded_at
                    .ok_or_else(|| M::Error::missing_field("last_succeeded_at"))?;

                let content = SecurityMonitoringScheduledRuleExecutionsAttributes {
                    current_rule_compatible_version,
                    execution_count,
                    failed_executions,
                    last_execution_at,
                    last_status,
                    last_succeeded_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringScheduledRuleExecutionsAttributesVisitor)
    }
}
