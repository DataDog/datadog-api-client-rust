// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The stored SLO burn-rate snapshot, if available. This detail is returned when you get a single journey and can be omitted from search results. An omitted numeric field doesn't mean the value is zero.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DemJourneyBurnRateSnapshot {
    /// The percentage of the error budget consumed over the snapshot window. For example, `12.5` means 12.5% of the budget is consumed. Values above 100 indicate that the budget is exceeded.
    #[serde(rename = "error_budget_consumed")]
    pub error_budget_consumed: Option<f64>,
    /// The time this snapshot was computed or stored, if available. Use this value to assess the freshness of the snapshot, independent of the requested analysis window.
    #[serde(rename = "indexed_at")]
    pub indexed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Window over which this burn rate and budget-consumed value were computed.
    #[serde(rename = "timeframe")]
    pub timeframe: Option<String>,
    /// The burn rate as a multiple of the sustainable error rate. A value of 1 means the error budget is being consumed at exactly the sustainable rate. This value isn't a percentage of budget consumed.
    #[serde(rename = "value")]
    pub value: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DemJourneyBurnRateSnapshot {
    pub fn new() -> DemJourneyBurnRateSnapshot {
        DemJourneyBurnRateSnapshot {
            error_budget_consumed: None,
            indexed_at: None,
            timeframe: None,
            value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn error_budget_consumed(mut self, value: f64) -> Self {
        self.error_budget_consumed = Some(value);
        self
    }

    pub fn indexed_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.indexed_at = Some(value);
        self
    }

    pub fn timeframe(mut self, value: String) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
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

impl Default for DemJourneyBurnRateSnapshot {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for DemJourneyBurnRateSnapshot {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DemJourneyBurnRateSnapshotVisitor;
        impl<'a> Visitor<'a> for DemJourneyBurnRateSnapshotVisitor {
            type Value = DemJourneyBurnRateSnapshot;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut error_budget_consumed: Option<f64> = None;
                let mut indexed_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut timeframe: Option<String> = None;
                let mut value: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "error_budget_consumed" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            error_budget_consumed =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "indexed_at" => {
                            if v.is_null() {
                                continue;
                            }
                            indexed_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "timeframe" => {
                            if v.is_null() {
                                continue;
                            }
                            timeframe = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = DemJourneyBurnRateSnapshot {
                    error_budget_consumed,
                    indexed_at,
                    timeframe,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DemJourneyBurnRateSnapshotVisitor)
    }
}
