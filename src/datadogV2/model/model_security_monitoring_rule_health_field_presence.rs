// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The presence of a field the rule's queries rely on, within a scope.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHealthFieldPresence {
    /// The name of the field.
    #[serde(rename = "fieldName")]
    pub field_name: String,
    /// The field value the rule's query matches, as it appears in logs. Only present when the query matches a value.
    #[serde(rename = "fieldValue")]
    pub field_value: Option<String>,
    /// The drift gates evaluated on the field, each `true` when the gate fired. Only present when
    /// `includeFieldGates` is `true`.
    #[serde(rename = "gates")]
    pub gates: Option<crate::datadogV2::model::SecurityMonitoringRuleHealthFieldGates>,
    /// The number of logs containing the field in the latest evaluation. Only present when available.
    #[serde(rename = "logCount")]
    pub log_count: Option<i64>,
    /// The field's daily log counts over the last 30 days, in ascending date order. Days
    /// without data are omitted. Only present when `includeLogCounts` is `true`.
    #[serde(rename = "logCounts")]
    pub log_counts: Option<Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthLogCount>>,
    /// The rate at which the field is present in the scope's logs. Only present when available.
    #[serde(rename = "presenceRate")]
    pub presence_rate: Option<f64>,
    /// The relative change between `logCount` and the field's 29-day baseline average log count,
    /// or `null` if either value is missing.
    #[serialize_always]
    #[serde(rename = "presenceRateChange")]
    pub presence_rate_change: Option<f64>,
    /// The log scope the field presence is measured in, as a `source`, `service`, or `@ocsf.class_uid`
    /// query, such as `source:cloudtrail`.
    #[serde(rename = "scope")]
    pub scope: String,
    /// The presence status of a field.
    /// - `MONITORING`: no issue was found with the field.
    /// - `DRIFTING`: the field's log volume drifted from its baseline.
    /// - `TRAILING_SILENCE`: the field stopped appearing in recent logs.
    /// - `NO_MATCHES`: the field did not appear in any log of the period.
    /// - `UNSUPPORTED`: the field has no presence data.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresenceStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHealthFieldPresence {
    pub fn new(
        field_name: String,
        presence_rate_change: Option<f64>,
        scope: String,
        status: crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresenceStatus,
    ) -> SecurityMonitoringRuleHealthFieldPresence {
        SecurityMonitoringRuleHealthFieldPresence {
            field_name,
            field_value: None,
            gates: None,
            log_count: None,
            log_counts: None,
            presence_rate: None,
            presence_rate_change,
            scope,
            status,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn field_value(mut self, value: String) -> Self {
        self.field_value = Some(value);
        self
    }

    pub fn gates(
        mut self,
        value: crate::datadogV2::model::SecurityMonitoringRuleHealthFieldGates,
    ) -> Self {
        self.gates = Some(value);
        self
    }

    pub fn log_count(mut self, value: i64) -> Self {
        self.log_count = Some(value);
        self
    }

    pub fn log_counts(
        mut self,
        value: Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthLogCount>,
    ) -> Self {
        self.log_counts = Some(value);
        self
    }

    pub fn presence_rate(mut self, value: f64) -> Self {
        self.presence_rate = Some(value);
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthFieldPresence {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHealthFieldPresenceVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHealthFieldPresenceVisitor {
            type Value = SecurityMonitoringRuleHealthFieldPresence;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut field_name: Option<String> = None;
                let mut field_value: Option<String> = None;
                let mut gates: Option<
                    crate::datadogV2::model::SecurityMonitoringRuleHealthFieldGates,
                > = None;
                let mut log_count: Option<i64> = None;
                let mut log_counts: Option<
                    Vec<crate::datadogV2::model::SecurityMonitoringRuleHealthLogCount>,
                > = None;
                let mut presence_rate: Option<f64> = None;
                let mut presence_rate_change: Option<Option<f64>> = None;
                let mut scope: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresenceStatus,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "fieldName" => {
                            field_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fieldValue" => {
                            if v.is_null() {
                                continue;
                            }
                            field_value =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gates" => {
                            if v.is_null() {
                                continue;
                            }
                            gates = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "logCount" => {
                            if v.is_null() {
                                continue;
                            }
                            log_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "logCounts" => {
                            if v.is_null() {
                                continue;
                            }
                            log_counts = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "presenceRate" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            presence_rate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "presenceRateChange" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            presence_rate_change =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityMonitoringRuleHealthFieldPresenceStatus::UnparsedObject(_status) => {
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
                let field_name = field_name.ok_or_else(|| M::Error::missing_field("field_name"))?;
                let presence_rate_change = presence_rate_change
                    .ok_or_else(|| M::Error::missing_field("presence_rate_change"))?;
                let scope = scope.ok_or_else(|| M::Error::missing_field("scope"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = SecurityMonitoringRuleHealthFieldPresence {
                    field_name,
                    field_value,
                    gates,
                    log_count,
                    log_counts,
                    presence_rate,
                    presence_rate_change,
                    scope,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHealthFieldPresenceVisitor)
    }
}
