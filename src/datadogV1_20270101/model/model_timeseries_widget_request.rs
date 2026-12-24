// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Timeseries Widget Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TimeseriesWidgetRequest {
    TimeseriesWidgetMetricRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetMetricRequest>,
    ),
    TimeseriesWidgetFormulaRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetFormulaRequest>,
    ),
    TimeseriesWidgetLogRequest(Box<crate::datadogV1_20270101::model::TimeseriesWidgetLogRequest>),
    TimeseriesWidgetApmRequest(Box<crate::datadogV1_20270101::model::TimeseriesWidgetApmRequest>),
    TimeseriesWidgetNetworkRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetNetworkRequest>,
    ),
    TimeseriesWidgetRumRequest(Box<crate::datadogV1_20270101::model::TimeseriesWidgetRumRequest>),
    TimeseriesWidgetSecurityRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetSecurityRequest>,
    ),
    TimeseriesWidgetEventRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetEventRequest>,
    ),
    TimeseriesWidgetProfilingMetricsRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetProfilingMetricsRequest>,
    ),
    TimeseriesWidgetAuditRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetAuditRequest>,
    ),
    TimeseriesWidgetProcessRequest(
        Box<crate::datadogV1_20270101::model::TimeseriesWidgetProcessRequest>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TimeseriesWidgetRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetMetricRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetMetricRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetFormulaRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetFormulaRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetLogRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetLogRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetApmRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetApmRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetNetworkRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetNetworkRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetRumRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetRumRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetSecurityRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetSecurityRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetEventRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetEventRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetProfilingMetricsRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetProfilingMetricsRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetAuditRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetAuditRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TimeseriesWidgetProcessRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TimeseriesWidgetRequest::TimeseriesWidgetProcessRequest(_v));
            }
        }

        return Ok(TimeseriesWidgetRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
