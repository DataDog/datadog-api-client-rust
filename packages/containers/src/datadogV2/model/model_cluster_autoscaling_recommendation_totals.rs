// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Hourly cost totals across all returned node pools.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterAutoscalingRecommendationTotals {
    /// Estimated hourly cost of the current configuration in US dollars.
    #[serde(rename = "current_cost_per_hour")]
    pub current_cost_per_hour: f64,
    /// Estimated hourly cost of the recommended configuration in US dollars.
    #[serde(rename = "recommended_cost_per_hour")]
    pub recommended_cost_per_hour: f64,
    /// Estimated hourly savings in US dollars.
    #[serde(rename = "savings_per_hour")]
    pub savings_per_hour: f64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ClusterAutoscalingRecommendationTotals {
    pub fn new(
        current_cost_per_hour: f64,
        recommended_cost_per_hour: f64,
        savings_per_hour: f64,
    ) -> ClusterAutoscalingRecommendationTotals {
        ClusterAutoscalingRecommendationTotals {
            current_cost_per_hour,
            recommended_cost_per_hour,
            savings_per_hour,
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

impl<'de> Deserialize<'de> for ClusterAutoscalingRecommendationTotals {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ClusterAutoscalingRecommendationTotalsVisitor;
        impl<'a> Visitor<'a> for ClusterAutoscalingRecommendationTotalsVisitor {
            type Value = ClusterAutoscalingRecommendationTotals;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut current_cost_per_hour: Option<f64> = None;
                let mut recommended_cost_per_hour: Option<f64> = None;
                let mut savings_per_hour: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "current_cost_per_hour" => {
                            current_cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommended_cost_per_hour" => {
                            recommended_cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "savings_per_hour" => {
                            savings_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let current_cost_per_hour = current_cost_per_hour
                    .ok_or_else(|| M::Error::missing_field("current_cost_per_hour"))?;
                let recommended_cost_per_hour = recommended_cost_per_hour
                    .ok_or_else(|| M::Error::missing_field("recommended_cost_per_hour"))?;
                let savings_per_hour =
                    savings_per_hour.ok_or_else(|| M::Error::missing_field("savings_per_hour"))?;

                let content = ClusterAutoscalingRecommendationTotals {
                    current_cost_per_hour,
                    recommended_cost_per_hour,
                    savings_per_hour,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ClusterAutoscalingRecommendationTotalsVisitor)
    }
}
