// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Organization settings for Bits Security Analyst.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSettingsAttributes {
    /// Whether Bits Security Analyst investigations are enabled for the organization.
    #[serde(rename = "activated")]
    pub activated: bool,
    /// Minimum count of prior benign investigations before suggesting rule tuning (`>= 1`).
    #[serde(rename = "benign_noise_threshold")]
    pub benign_noise_threshold: i64,
    /// Optional signal filter query limiting which signals Bits Security Analyst investigates.
    #[serde(rename = "filter_query")]
    pub filter_query: String,
    /// Signal grouping configuration for Bits Security Analyst investigations.
    #[serde(rename = "grouping_settings")]
    pub grouping_settings: crate::datadogV2::model::SecurityAgentGroupingSettings,
    /// Whether Bits Security Analyst runs in standalone mode.
    #[serde(rename = "is_standalone")]
    pub is_standalone: bool,
    /// Minimum percentage of signals filtered before suggesting a rule tuning adjustment (`1` to `100`).
    #[serde(rename = "min_filtered_pct")]
    pub min_filtered_pct: i32,
    /// Minimum Cloud SIEM signal severity investigated by Bits Security Analyst
    /// (`0` = info, `1` = low, `2` = medium, `3` = high, `4` = critical).
    #[serde(rename = "min_severity")]
    pub min_severity: i32,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSettingsAttributes {
    pub fn new(
        activated: bool,
        benign_noise_threshold: i64,
        filter_query: String,
        grouping_settings: crate::datadogV2::model::SecurityAgentGroupingSettings,
        is_standalone: bool,
        min_filtered_pct: i32,
        min_severity: i32,
    ) -> SecurityAgentSettingsAttributes {
        SecurityAgentSettingsAttributes {
            activated,
            benign_noise_threshold,
            filter_query,
            grouping_settings,
            is_standalone,
            min_filtered_pct,
            min_severity,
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

impl<'de> Deserialize<'de> for SecurityAgentSettingsAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSettingsAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSettingsAttributesVisitor {
            type Value = SecurityAgentSettingsAttributes;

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
                            activated = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "benign_noise_threshold" => {
                            benign_noise_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter_query" => {
                            filter_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "grouping_settings" => {
                            grouping_settings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_standalone" => {
                            is_standalone =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_filtered_pct" => {
                            min_filtered_pct =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_severity" => {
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
                let activated = activated.ok_or_else(|| M::Error::missing_field("activated"))?;
                let benign_noise_threshold = benign_noise_threshold
                    .ok_or_else(|| M::Error::missing_field("benign_noise_threshold"))?;
                let filter_query =
                    filter_query.ok_or_else(|| M::Error::missing_field("filter_query"))?;
                let grouping_settings = grouping_settings
                    .ok_or_else(|| M::Error::missing_field("grouping_settings"))?;
                let is_standalone =
                    is_standalone.ok_or_else(|| M::Error::missing_field("is_standalone"))?;
                let min_filtered_pct =
                    min_filtered_pct.ok_or_else(|| M::Error::missing_field("min_filtered_pct"))?;
                let min_severity =
                    min_severity.ok_or_else(|| M::Error::missing_field("min_severity"))?;

                let content = SecurityAgentSettingsAttributes {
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

        deserializer.deserialize_any(SecurityAgentSettingsAttributesVisitor)
    }
}
