// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Topology request or list of custom topology requests to display in the widget.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TopologyMapWidgetDefinitionRequests {
    ServiceMapTopologyRequestList(Vec<crate::datadogV1_20270101::model::ServiceMapTopologyRequest>),
    DataStreamsTopologyRequestList(
        Vec<crate::datadogV1_20270101::model::DataStreamsTopologyRequest>,
    ),
    NetworkPathTopologyRequestList(
        Vec<crate::datadogV1_20270101::model::NetworkPathTopologyRequest>,
    ),
    DataObservabilityLineageTopologyRequestList(
        Vec<crate::datadogV1_20270101::model::DataObservabilityLineageTopologyRequest>,
    ),
    CustomTopologyMapTileDefRequestList(
        Vec<crate::datadogV1_20270101::model::CustomTopologyMapTileDefRequest>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TopologyMapWidgetDefinitionRequests {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::ServiceMapTopologyRequest>,
        >(value.clone())
        {
            return Ok(TopologyMapWidgetDefinitionRequests::ServiceMapTopologyRequestList(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::DataStreamsTopologyRequest>,
        >(value.clone())
        {
            return Ok(TopologyMapWidgetDefinitionRequests::DataStreamsTopologyRequestList(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::NetworkPathTopologyRequest>,
        >(value.clone())
        {
            return Ok(TopologyMapWidgetDefinitionRequests::NetworkPathTopologyRequestList(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::DataObservabilityLineageTopologyRequest>,
        >(value.clone())
        {
            return Ok(
                TopologyMapWidgetDefinitionRequests::DataObservabilityLineageTopologyRequestList(
                    _v,
                ),
            );
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::CustomTopologyMapTileDefRequest>,
        >(value.clone())
        {
            return Ok(
                TopologyMapWidgetDefinitionRequests::CustomTopologyMapTileDefRequestList(_v),
            );
        }

        return Ok(TopologyMapWidgetDefinitionRequests::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
