// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Cost, utilization, and capacity values for a node pool configuration.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterAutoscalingRecommendationResources {
    /// Estimated hourly cost in US dollars.
    #[serde(rename = "cost_per_hour")]
    pub cost_per_hour: f64,
    /// Total CPU capacity in millicores.
    #[serde(rename = "cpu_millicores")]
    pub cpu_millicores: i64,
    /// CPU utilization as a fraction between 0 and 1.
    #[serde(rename = "cpu_usage_percent")]
    pub cpu_usage_percent: f64,
    /// Estimated hourly cost of idle capacity in US dollars.
    #[serde(rename = "idle_cost_per_hour")]
    pub idle_cost_per_hour: f64,
    /// Total memory capacity in bytes.
    #[serde(rename = "memory_bytes")]
    pub memory_bytes: i64,
    /// Memory utilization as a fraction between 0 and 1.
    #[serde(rename = "memory_usage_percent")]
    pub memory_usage_percent: f64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ClusterAutoscalingRecommendationResources {
    pub fn new(
        cost_per_hour: f64,
        cpu_millicores: i64,
        cpu_usage_percent: f64,
        idle_cost_per_hour: f64,
        memory_bytes: i64,
        memory_usage_percent: f64,
    ) -> ClusterAutoscalingRecommendationResources {
        ClusterAutoscalingRecommendationResources {
            cost_per_hour,
            cpu_millicores,
            cpu_usage_percent,
            idle_cost_per_hour,
            memory_bytes,
            memory_usage_percent,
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

impl<'de> Deserialize<'de> for ClusterAutoscalingRecommendationResources {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ClusterAutoscalingRecommendationResourcesVisitor;
        impl<'a> Visitor<'a> for ClusterAutoscalingRecommendationResourcesVisitor {
            type Value = ClusterAutoscalingRecommendationResources;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cost_per_hour: Option<f64> = None;
                let mut cpu_millicores: Option<i64> = None;
                let mut cpu_usage_percent: Option<f64> = None;
                let mut idle_cost_per_hour: Option<f64> = None;
                let mut memory_bytes: Option<i64> = None;
                let mut memory_usage_percent: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cost_per_hour" => {
                            cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cpu_millicores" => {
                            cpu_millicores =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cpu_usage_percent" => {
                            cpu_usage_percent =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "idle_cost_per_hour" => {
                            idle_cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "memory_bytes" => {
                            memory_bytes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "memory_usage_percent" => {
                            memory_usage_percent =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let cost_per_hour =
                    cost_per_hour.ok_or_else(|| M::Error::missing_field("cost_per_hour"))?;
                let cpu_millicores =
                    cpu_millicores.ok_or_else(|| M::Error::missing_field("cpu_millicores"))?;
                let cpu_usage_percent = cpu_usage_percent
                    .ok_or_else(|| M::Error::missing_field("cpu_usage_percent"))?;
                let idle_cost_per_hour = idle_cost_per_hour
                    .ok_or_else(|| M::Error::missing_field("idle_cost_per_hour"))?;
                let memory_bytes =
                    memory_bytes.ok_or_else(|| M::Error::missing_field("memory_bytes"))?;
                let memory_usage_percent = memory_usage_percent
                    .ok_or_else(|| M::Error::missing_field("memory_usage_percent"))?;

                let content = ClusterAutoscalingRecommendationResources {
                    cost_per_hour,
                    cpu_millicores,
                    cpu_usage_percent,
                    idle_cost_per_hour,
                    memory_bytes,
                    memory_usage_percent,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ClusterAutoscalingRecommendationResourcesVisitor)
    }
}
