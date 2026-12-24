// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// List of widget requests.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HostMapWidgetDefinitionRequests {
    MetricHostmapRequests(Box<crate::datadogV1_20270101::model::MetricHostmapRequests>),
    HostmapInfrastructureRequest(
        Box<crate::datadogV1_20270101::model::HostmapInfrastructureRequest>,
    ),
    HostmapDataProjectionRequest(
        Box<crate::datadogV1_20270101::model::HostmapDataProjectionRequest>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for HostMapWidgetDefinitionRequests {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::MetricHostmapRequests>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HostMapWidgetDefinitionRequests::MetricHostmapRequests(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HostmapInfrastructureRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HostMapWidgetDefinitionRequests::HostmapInfrastructureRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HostmapDataProjectionRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HostMapWidgetDefinitionRequests::HostmapDataProjectionRequest(_v));
            }
        }

        return Ok(HostMapWidgetDefinitionRequests::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
