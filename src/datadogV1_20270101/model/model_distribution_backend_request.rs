// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Distribution Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum DistributionBackendRequest {
    DistributionBackendRequestFormula(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestFormula>,
    ),
    StyledMetricRequest(Box<crate::datadogV1_20270101::model::StyledMetricRequest>),
    DistributionBackendRequestLogQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestLogQuery>,
    ),
    DistributionBackendRequestApmQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestApmQuery>,
    ),
    DistributionBackendRequestNetworkQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestNetworkQuery>,
    ),
    DistributionBackendRequestRumQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestRumQuery>,
    ),
    DistributionBackendRequestSecurityQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestSecurityQuery>,
    ),
    DistributionBackendRequestEventQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestEventQuery>,
    ),
    DistributionBackendRequestProfileMetricsQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestProfileMetricsQuery>,
    ),
    DistributionBackendRequestAuditQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestAuditQuery>,
    ),
    DistributionBackendRequestApmStatsQuery(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestApmStatsQuery>,
    ),
    StyledProcessRequest(Box<crate::datadogV1_20270101::model::StyledProcessRequest>),
    StyledMetricsHistogramRequest(
        Box<crate::datadogV1_20270101::model::StyledMetricsHistogramRequest>,
    ),
    DistributionBackendRequestHistogram(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram>,
    ),
    DistributionBackendRequestHistogram2(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram2>,
    ),
    DistributionBackendRequestHistogram3(
        Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram3>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for DistributionBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestFormula(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledMetricRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::StyledMetricRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestLogQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestLogQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestApmQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestApmQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestNetworkQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestNetworkQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestRumQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestRumQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestSecurityQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestSecurityQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestProfileMetricsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    DistributionBackendRequest::DistributionBackendRequestProfileMetricsQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestAuditQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestAuditQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestApmStatsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestApmStatsQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledProcessRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::StyledProcessRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::StyledMetricsHistogramRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::StyledMetricsHistogramRequest(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestHistogram(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram2>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestHistogram2(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::DistributionBackendRequestHistogram3>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(DistributionBackendRequest::DistributionBackendRequestHistogram3(_v));
            }
        }

        return Ok(DistributionBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
