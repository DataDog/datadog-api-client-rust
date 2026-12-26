// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A failure from the rule's execution history.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringScheduledRuleFailedExecution {
    /// The time of the failure, in milliseconds since the Unix epoch.
    #[serde(rename = "failedAt")]
    pub failed_at: i64,
    /// The failure category. `rule_configuration` means the rule, or the dataset it references, can't run as written. `query_result_too_large` means the query result is too large. `internal_error` means an internal error occurred, usually temporary. `unknown` means the failure details are unavailable, for example because they aged out of the history.
    #[serde(rename = "failureReason")]
    pub failure_reason: crate::datadogV2::model::SecurityMonitoringScheduledRuleFailureReason,
    /// A message about the failure.
    #[serde(rename = "hint")]
    pub hint: String,
    /// The compatible version of the rule when the execution failed. Compare with `currentRuleCompatibleVersion` to see whether the failure occurred on the current version.
    #[serde(rename = "ruleCompatibleVersion")]
    pub rule_compatible_version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringScheduledRuleFailedExecution {
    pub fn new(
        failed_at: i64,
        failure_reason: crate::datadogV2::model::SecurityMonitoringScheduledRuleFailureReason,
        hint: String,
        rule_compatible_version: i64,
    ) -> SecurityMonitoringScheduledRuleFailedExecution {
        SecurityMonitoringScheduledRuleFailedExecution {
            failed_at,
            failure_reason,
            hint,
            rule_compatible_version,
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

impl<'de> Deserialize<'de> for SecurityMonitoringScheduledRuleFailedExecution {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringScheduledRuleFailedExecutionVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringScheduledRuleFailedExecutionVisitor {
            type Value = SecurityMonitoringScheduledRuleFailedExecution;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut failed_at: Option<i64> = None;
                let mut failure_reason: Option<
                    crate::datadogV2::model::SecurityMonitoringScheduledRuleFailureReason,
                > = None;
                let mut hint: Option<String> = None;
                let mut rule_compatible_version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "failedAt" => {
                            failed_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "failureReason" => {
                            failure_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _failure_reason) = failure_reason {
                                match _failure_reason {
                                    crate::datadogV2::model::SecurityMonitoringScheduledRuleFailureReason::UnparsedObject(_failure_reason) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "hint" => {
                            hint = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ruleCompatibleVersion" => {
                            rule_compatible_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let failed_at = failed_at.ok_or_else(|| M::Error::missing_field("failed_at"))?;
                let failure_reason =
                    failure_reason.ok_or_else(|| M::Error::missing_field("failure_reason"))?;
                let hint = hint.ok_or_else(|| M::Error::missing_field("hint"))?;
                let rule_compatible_version = rule_compatible_version
                    .ok_or_else(|| M::Error::missing_field("rule_compatible_version"))?;

                let content = SecurityMonitoringScheduledRuleFailedExecution {
                    failed_at,
                    failure_reason,
                    hint,
                    rule_compatible_version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringScheduledRuleFailedExecutionVisitor)
    }
}
