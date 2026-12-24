// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Heatmap Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HeatmapBackendRequest {
    StyledMetricRequest(Box<crate::datadogV1_20270101::model::StyledMetricRequest>),
    HeatmapBackendRequestFormula(
        Box<crate::datadogV1_20270101::model::HeatmapBackendRequestFormula>,
    ),
    StyledProcessRequest(Box<crate::datadogV1_20270101::model::StyledProcessRequest>),
    StyledMetricsHistogramRequest(
        Box<crate::datadogV1_20270101::model::StyledMetricsHistogramRequest>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for HeatmapBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledMetricRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatmapBackendRequest::StyledMetricRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::HeatmapBackendRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatmapBackendRequest::HeatmapBackendRequestFormula(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledProcessRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatmapBackendRequest::StyledProcessRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledMetricsHistogramRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(HeatmapBackendRequest::StyledMetricsHistogramRequest(_v));
            }
        }

        return Ok(HeatmapBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
