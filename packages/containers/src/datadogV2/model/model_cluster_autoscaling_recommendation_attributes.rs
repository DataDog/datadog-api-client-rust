// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The recommended and current capacity for one node pool.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterAutoscalingRecommendationAttributes {
    /// The instance type allocations in the recommendation.
    #[serde(rename = "allocations")]
    pub allocations: Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAllocation>,
    /// The cloud provider of the cluster.
    #[serde(rename = "cloud_provider")]
    pub cloud_provider: String,
    /// The Kubernetes cluster ID.
    #[serde(rename = "cluster_id")]
    pub cluster_id: String,
    /// The Kubernetes cluster name.
    #[serde(rename = "cluster_name")]
    pub cluster_name: String,
    /// Cost, utilization, and capacity values for a node pool configuration.
    #[serde(rename = "current")]
    pub current: crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
    /// The recommended node pool name.
    #[serde(rename = "nodepool")]
    pub nodepool: String,
    /// A Karpenter `karpenter.sh/v1` NodePool manifest encoded as JSON. The top-level `metadata` of the NodePool includes the recommendation version.
    #[serde(rename = "nodepool_spec")]
    pub nodepool_spec: String,
    /// The parent node pool name, when this recommendation was derived from another node pool.
    #[serde(rename = "parent_nodepool")]
    pub parent_nodepool: Option<String>,
    /// Cost, utilization, and capacity values for a node pool configuration.
    #[serde(rename = "recommended")]
    pub recommended: crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
    /// The cloud region of the cluster.
    #[serde(rename = "region")]
    pub region: String,
    /// The cloud availability zones used by the node pool.
    #[serde(rename = "zones")]
    pub zones: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ClusterAutoscalingRecommendationAttributes {
    pub fn new(
        allocations: Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAllocation>,
        cloud_provider: String,
        cluster_id: String,
        cluster_name: String,
        current: crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
        nodepool: String,
        nodepool_spec: String,
        recommended: crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
        region: String,
        zones: Vec<String>,
    ) -> ClusterAutoscalingRecommendationAttributes {
        ClusterAutoscalingRecommendationAttributes {
            allocations,
            cloud_provider,
            cluster_id,
            cluster_name,
            current,
            nodepool,
            nodepool_spec,
            parent_nodepool: None,
            recommended,
            region,
            zones,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn parent_nodepool(mut self, value: String) -> Self {
        self.parent_nodepool = Some(value);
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

impl<'de> Deserialize<'de> for ClusterAutoscalingRecommendationAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ClusterAutoscalingRecommendationAttributesVisitor;
        impl<'a> Visitor<'a> for ClusterAutoscalingRecommendationAttributesVisitor {
            type Value = ClusterAutoscalingRecommendationAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut allocations: Option<
                    Vec<crate::datadogV2::model::ClusterAutoscalingRecommendationAllocation>,
                > = None;
                let mut cloud_provider: Option<String> = None;
                let mut cluster_id: Option<String> = None;
                let mut cluster_name: Option<String> = None;
                let mut current: Option<
                    crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
                > = None;
                let mut nodepool: Option<String> = None;
                let mut nodepool_spec: Option<String> = None;
                let mut parent_nodepool: Option<String> = None;
                let mut recommended: Option<
                    crate::datadogV2::model::ClusterAutoscalingRecommendationResources,
                > = None;
                let mut region: Option<String> = None;
                let mut zones: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "allocations" => {
                            allocations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cloud_provider" => {
                            cloud_provider =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cluster_id" => {
                            cluster_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cluster_name" => {
                            cluster_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "current" => {
                            current = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "nodepool" => {
                            nodepool = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "nodepool_spec" => {
                            nodepool_spec =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent_nodepool" => {
                            if v.is_null() {
                                continue;
                            }
                            parent_nodepool =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommended" => {
                            recommended =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "region" => {
                            region = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "zones" => {
                            zones = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let allocations =
                    allocations.ok_or_else(|| M::Error::missing_field("allocations"))?;
                let cloud_provider =
                    cloud_provider.ok_or_else(|| M::Error::missing_field("cloud_provider"))?;
                let cluster_id = cluster_id.ok_or_else(|| M::Error::missing_field("cluster_id"))?;
                let cluster_name =
                    cluster_name.ok_or_else(|| M::Error::missing_field("cluster_name"))?;
                let current = current.ok_or_else(|| M::Error::missing_field("current"))?;
                let nodepool = nodepool.ok_or_else(|| M::Error::missing_field("nodepool"))?;
                let nodepool_spec =
                    nodepool_spec.ok_or_else(|| M::Error::missing_field("nodepool_spec"))?;
                let recommended =
                    recommended.ok_or_else(|| M::Error::missing_field("recommended"))?;
                let region = region.ok_or_else(|| M::Error::missing_field("region"))?;
                let zones = zones.ok_or_else(|| M::Error::missing_field("zones"))?;

                let content = ClusterAutoscalingRecommendationAttributes {
                    allocations,
                    cloud_provider,
                    cluster_id,
                    cluster_name,
                    current,
                    nodepool,
                    nodepool_spec,
                    parent_nodepool,
                    recommended,
                    region,
                    zones,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ClusterAutoscalingRecommendationAttributesVisitor)
    }
}
