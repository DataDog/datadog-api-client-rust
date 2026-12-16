// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Summary of the latest reconciliation job for the configuration policy, or `null` if none
/// has run.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FleetConfigPolicyV2ReconciliationSummary {
    /// Number of hosts in each reconciliation status.
    #[serde(rename = "counts_per_status")]
    pub counts_per_status: std::collections::BTreeMap<String, i64>,
    /// Unix timestamp in seconds when the reconciliation job finished, or `null` if still
    /// running.
    #[serialize_always]
    #[serde(rename = "end_time_unix")]
    pub end_time_unix: Option<i64>,
    /// High-level execution status of the reconciliation job.
    #[serde(rename = "high_level_status")]
    pub high_level_status: String,
    /// Unique identifier of the latest reconciliation job.
    #[serde(rename = "job_id")]
    pub job_id: String,
    /// Unix timestamp in seconds when the reconciliation job started.
    #[serde(rename = "start_time_unix")]
    pub start_time_unix: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FleetConfigPolicyV2ReconciliationSummary {
    pub fn new(
        counts_per_status: std::collections::BTreeMap<String, i64>,
        end_time_unix: Option<i64>,
        high_level_status: String,
        job_id: String,
        start_time_unix: i64,
    ) -> FleetConfigPolicyV2ReconciliationSummary {
        FleetConfigPolicyV2ReconciliationSummary {
            counts_per_status,
            end_time_unix,
            high_level_status,
            job_id,
            start_time_unix,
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

impl<'de> Deserialize<'de> for FleetConfigPolicyV2ReconciliationSummary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FleetConfigPolicyV2ReconciliationSummaryVisitor;
        impl<'a> Visitor<'a> for FleetConfigPolicyV2ReconciliationSummaryVisitor {
            type Value = FleetConfigPolicyV2ReconciliationSummary;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut counts_per_status: Option<std::collections::BTreeMap<String, i64>> = None;
                let mut end_time_unix: Option<Option<i64>> = None;
                let mut high_level_status: Option<String> = None;
                let mut job_id: Option<String> = None;
                let mut start_time_unix: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "counts_per_status" => {
                            counts_per_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "end_time_unix" => {
                            end_time_unix =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "high_level_status" => {
                            high_level_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "job_id" => {
                            job_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_time_unix" => {
                            start_time_unix =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let counts_per_status = counts_per_status
                    .ok_or_else(|| M::Error::missing_field("counts_per_status"))?;
                let end_time_unix =
                    end_time_unix.ok_or_else(|| M::Error::missing_field("end_time_unix"))?;
                let high_level_status = high_level_status
                    .ok_or_else(|| M::Error::missing_field("high_level_status"))?;
                let job_id = job_id.ok_or_else(|| M::Error::missing_field("job_id"))?;
                let start_time_unix =
                    start_time_unix.ok_or_else(|| M::Error::missing_field("start_time_unix"))?;

                let content = FleetConfigPolicyV2ReconciliationSummary {
                    counts_per_status,
                    end_time_unix,
                    high_level_status,
                    job_id,
                    start_time_unix,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FleetConfigPolicyV2ReconciliationSummaryVisitor)
    }
}
