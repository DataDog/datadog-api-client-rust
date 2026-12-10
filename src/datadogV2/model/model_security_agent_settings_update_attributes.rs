// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes to partially update on Bits Security Analyst organization settings.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSettingsUpdateAttributes {
    /// Enable or pause Bits Security Analyst investigations. Activation does not auto-enable rules; pausing is
    /// non-destructive and preserves existing rule activations, filter query, and minimum severity.
    #[serde(rename = "activated")]
    pub activated: Option<bool>,
    /// Minimum count of prior benign investigations before suggesting rule tuning (`>= 1`).
    #[serde(rename = "benign_noise_threshold")]
    pub benign_noise_threshold: Option<i64>,
    /// Signal filter query limiting which signals Bits Security Analyst investigates.
    #[serde(rename = "filter_query")]
    pub filter_query: Option<String>,
    /// Signal grouping configuration for Bits Security Analyst investigations.
    #[serde(rename = "grouping_settings")]
    pub grouping_settings: Option<crate::datadogV2::model::SecurityAgentGroupingSettings>,
    /// Whether Bits Security Analyst runs in standalone mode.
    #[serde(rename = "is_standalone")]
    pub is_standalone: Option<bool>,
    /// Minimum percentage of signals filtered before suggesting a rule tuning adjustment (`1` to `100`).
    #[serde(rename = "min_filtered_pct")]
    pub min_filtered_pct: Option<i32>,
    /// Minimum Cloud SIEM signal severity investigated by Bits Security Analyst
    /// (`0` = info, `1` = low, `2` = medium, `3` = high, `4` = critical).
    #[serde(rename = "min_severity")]
    pub min_severity: Option<i32>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSettingsUpdateAttributes {
    pub fn new() -> SecurityAgentSettingsUpdateAttributes {
        SecurityAgentSettingsUpdateAttributes {
            activated: None,
            benign_noise_threshold: None,
            filter_query: None,
            grouping_settings: None,
            is_standalone: None,
            min_filtered_pct: None,
            min_severity: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn activated(mut self, value: bool) -> Self {
        self.activated = Some(value);
        self
    }

    pub fn benign_noise_threshold(mut self, value: i64) -> Self {
        self.benign_noise_threshold = Some(value);
        self
    }

    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }

    pub fn grouping_settings(
        mut self,
        value: crate::datadogV2::model::SecurityAgentGroupingSettings,
    ) -> Self {
        self.grouping_settings = Some(value);
        self
    }

    pub fn is_standalone(mut self, value: bool) -> Self {
        self.is_standalone = Some(value);
        self
    }

    pub fn min_filtered_pct(mut self, value: i32) -> Self {
        self.min_filtered_pct = Some(value);
        self
    }

    pub fn min_severity(mut self, value: i32) -> Self {
        self.min_severity = Some(value);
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

impl Default for SecurityAgentSettingsUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityAgentSettingsUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSettingsUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSettingsUpdateAttributesVisitor {
            type Value = SecurityAgentSettingsUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut activated: Option<bool> = None;
                let mut benign_noise_threshold: Option<i64> = None;
                let mut filter_query: Option<String> = None;
                let mut grouping_settings: Option<
                    crate::datadogV2::model::SecurityAgentGroupingSettings,
                > = None;
                let mut is_standalone: Option<bool> = None;
                let mut min_filtered_pct: Option<i32> = None;
                let mut min_severity: Option<i32> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "activated" => {
                            if v.is_null() {
                                continue;
                            }
                            activated = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "benign_noise_threshold" => {
                            if v.is_null() {
                                continue;
                            }
                            benign_noise_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter_query" => {
                            if v.is_null() {
                                continue;
                            }
                            filter_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "grouping_settings" => {
                            if v.is_null() {
                                continue;
                            }
                            grouping_settings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_standalone" => {
                            if v.is_null() {
                                continue;
                            }
                            is_standalone =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_filtered_pct" => {
                            if v.is_null() {
                                continue;
                            }
                            min_filtered_pct =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_severity" => {
                            if v.is_null() {
                                continue;
                            }
                            min_severity =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SecurityAgentSettingsUpdateAttributes {
                    activated,
                    benign_noise_threshold,
                    filter_query,
                    grouping_settings,
                    is_standalone,
                    min_filtered_pct,
                    min_severity,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSettingsUpdateAttributesVisitor)
    }
}
