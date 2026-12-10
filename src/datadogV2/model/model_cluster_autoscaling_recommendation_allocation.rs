// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An instance type allocation in a recommendation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterAutoscalingRecommendationAllocation {
    /// Scheduling-equivalent alternative instance types.
    #[serde(rename = "alternate_instance_types")]
    pub alternate_instance_types:
        Option<Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAlternateInstanceType>>,
    /// The instance purchasing model.
    #[serde(rename = "capacity_type")]
    pub capacity_type: String,
    /// The estimated hourly cost of this allocation in US dollars.
    #[serde(rename = "cost_per_hour")]
    pub cost_per_hour: f64,
    /// The cloud instance type.
    #[serde(rename = "instance_type")]
    pub instance_type: String,
    /// The number of nodes of this instance type.
    #[serde(rename = "node_count")]
    pub node_count: i64,
    /// The performance-adjusted hourly cost in US dollars, when available.
    #[serde(rename = "performance_adjusted_cost_per_hour")]
    pub performance_adjusted_cost_per_hour: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ClusterAutoscalingRecommendationAllocation {
    pub fn new(
        capacity_type: String,
        cost_per_hour: f64,
        instance_type: String,
        node_count: i64,
    ) -> ClusterAutoscalingRecommendationAllocation {
        ClusterAutoscalingRecommendationAllocation {
            alternate_instance_types: None,
            capacity_type,
            cost_per_hour,
            instance_type,
            node_count,
            performance_adjusted_cost_per_hour: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn alternate_instance_types(
        mut self,
        value: Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAlternateInstanceType>,
    ) -> Self {
        self.alternate_instance_types = Some(value);
        self
    }

    pub fn performance_adjusted_cost_per_hour(mut self, value: f64) -> Self {
        self.performance_adjusted_cost_per_hour = Some(value);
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

impl<'de> Deserialize<'de> for ClusterAutoscalingRecommendationAllocation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ClusterAutoscalingRecommendationAllocationVisitor;
        impl<'a> Visitor<'a> for ClusterAutoscalingRecommendationAllocationVisitor {
            type Value = ClusterAutoscalingRecommendationAllocation;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut alternate_instance_types: Option<Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAlternateInstanceType>> = None;
                let mut capacity_type: Option<String> = None;
                let mut cost_per_hour: Option<f64> = None;
                let mut instance_type: Option<String> = None;
                let mut node_count: Option<i64> = None;
                let mut performance_adjusted_cost_per_hour: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "alternate_instance_types" => {
                            if v.is_null() {
                                continue;
                            }
                            alternate_instance_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "capacity_type" => {
                            capacity_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cost_per_hour" => {
                            cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "instance_type" => {
                            instance_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "node_count" => {
                            node_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "performance_adjusted_cost_per_hour" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            performance_adjusted_cost_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let capacity_type =
                    capacity_type.ok_or_else(|| M::Error::missing_field("capacity_type"))?;
                let cost_per_hour =
                    cost_per_hour.ok_or_else(|| M::Error::missing_field("cost_per_hour"))?;
                let instance_type =
                    instance_type.ok_or_else(|| M::Error::missing_field("instance_type"))?;
                let node_count = node_count.ok_or_else(|| M::Error::missing_field("node_count"))?;

                let content = ClusterAutoscalingRecommendationAllocation {
                    alternate_instance_types,
                    capacity_type,
                    cost_per_hour,
                    instance_type,
                    node_count,
                    performance_adjusted_cost_per_hour,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ClusterAutoscalingRecommendationAllocationVisitor)
    }
}
