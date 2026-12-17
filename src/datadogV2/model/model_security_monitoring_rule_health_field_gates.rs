// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The drift gates evaluated on the field, each `true` when the gate fired. Only present when
/// `includeFieldGates` is `true`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHealthFieldGates {
    /// The field did not appear in any log of the period.
    #[serde(rename = "allZero")]
    pub all_zero: bool,
    /// The drift is explained by a day-of-week pattern.
    #[serde(rename = "dowMisaligned")]
    pub dow_misaligned: bool,
    /// The field's log volume drifted from its baseline.
    #[serde(rename = "drift")]
    pub drift: bool,
    /// The field is too new to have a baseline.
    #[serde(rename = "fieldTooNew")]
    pub field_too_new: bool,
    /// The field has too little activity to detect drift.
    #[serde(rename = "insufficientActivity")]
    pub insufficient_activity: bool,
    /// The field has no baseline to compare against.
    #[serde(rename = "noBaseline")]
    pub no_baseline: bool,
    /// The whole scope's log volume drifted from its baseline.
    #[serde(rename = "scopeSelfDrift")]
    pub scope_self_drift: bool,
    /// The scope is too new to have a baseline.
    #[serde(rename = "scopeSelfTooNew")]
    pub scope_self_too_new: bool,
    /// The whole scope stopped receiving logs recently.
    #[serde(rename = "scopeZeroTrailing")]
    pub scope_zero_trailing: bool,
    /// The field stopped appearing in recent logs.
    #[serde(rename = "trailingSilence")]
    pub trailing_silence: bool,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHealthFieldGates {
    pub fn new(
        all_zero: bool,
        dow_misaligned: bool,
        drift: bool,
        field_too_new: bool,
        insufficient_activity: bool,
        no_baseline: bool,
        scope_self_drift: bool,
        scope_self_too_new: bool,
        scope_zero_trailing: bool,
        trailing_silence: bool,
    ) -> SecurityMonitoringRuleHealthFieldGates {
        SecurityMonitoringRuleHealthFieldGates {
            all_zero,
            dow_misaligned,
            drift,
            field_too_new,
            insufficient_activity,
            no_baseline,
            scope_self_drift,
            scope_self_too_new,
            scope_zero_trailing,
            trailing_silence,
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthFieldGates {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHealthFieldGatesVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHealthFieldGatesVisitor {
            type Value = SecurityMonitoringRuleHealthFieldGates;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut all_zero: Option<bool> = None;
                let mut dow_misaligned: Option<bool> = None;
                let mut drift: Option<bool> = None;
                let mut field_too_new: Option<bool> = None;
                let mut insufficient_activity: Option<bool> = None;
                let mut no_baseline: Option<bool> = None;
                let mut scope_self_drift: Option<bool> = None;
                let mut scope_self_too_new: Option<bool> = None;
                let mut scope_zero_trailing: Option<bool> = None;
                let mut trailing_silence: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "allZero" => {
                            all_zero = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dowMisaligned" => {
                            dow_misaligned =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "drift" => {
                            drift = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fieldTooNew" => {
                            field_too_new =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "insufficientActivity" => {
                            insufficient_activity =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "noBaseline" => {
                            no_baseline =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scopeSelfDrift" => {
                            scope_self_drift =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scopeSelfTooNew" => {
                            scope_self_too_new =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scopeZeroTrailing" => {
                            scope_zero_trailing =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "trailingSilence" => {
                            trailing_silence =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let all_zero = all_zero.ok_or_else(|| M::Error::missing_field("all_zero"))?;
                let dow_misaligned =
                    dow_misaligned.ok_or_else(|| M::Error::missing_field("dow_misaligned"))?;
                let drift = drift.ok_or_else(|| M::Error::missing_field("drift"))?;
                let field_too_new =
                    field_too_new.ok_or_else(|| M::Error::missing_field("field_too_new"))?;
                let insufficient_activity = insufficient_activity
                    .ok_or_else(|| M::Error::missing_field("insufficient_activity"))?;
                let no_baseline =
                    no_baseline.ok_or_else(|| M::Error::missing_field("no_baseline"))?;
                let scope_self_drift =
                    scope_self_drift.ok_or_else(|| M::Error::missing_field("scope_self_drift"))?;
                let scope_self_too_new = scope_self_too_new
                    .ok_or_else(|| M::Error::missing_field("scope_self_too_new"))?;
                let scope_zero_trailing = scope_zero_trailing
                    .ok_or_else(|| M::Error::missing_field("scope_zero_trailing"))?;
                let trailing_silence =
                    trailing_silence.ok_or_else(|| M::Error::missing_field("trailing_silence"))?;

                let content = SecurityMonitoringRuleHealthFieldGates {
                    all_zero,
                    dow_misaligned,
                    drift,
                    field_too_new,
                    insufficient_activity,
                    no_baseline,
                    scope_self_drift,
                    scope_self_too_new,
                    scope_zero_trailing,
                    trailing_silence,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHealthFieldGatesVisitor)
    }
}
