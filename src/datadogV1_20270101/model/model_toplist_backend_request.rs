// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Toplist Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ToplistBackendRequest {
    FormattedScalarFormulaRequest(
        Box<crate::datadogV1_20270101::model::FormattedScalarFormulaRequest>,
    ),
    ToplistBackendRequestQ(Box<crate::datadogV1_20270101::model::ToplistBackendRequestQ>),
    ToplistBackendRequestLogQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestLogQuery>,
    ),
    ToplistBackendRequestApmQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestApmQuery>,
    ),
    ToplistBackendRequestNetworkQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestNetworkQuery>,
    ),
    ToplistBackendRequestRumQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestRumQuery>,
    ),
    ToplistBackendRequestSecurityQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestSecurityQuery>,
    ),
    ToplistBackendRequestEventQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestEventQuery>,
    ),
    ToplistBackendRequestProfileMetricsQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestProfileMetricsQuery>,
    ),
    ToplistBackendRequestAuditQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestAuditQuery>,
    ),
    ToplistBackendRequestProcessQuery(
        Box<crate::datadogV1_20270101::model::ToplistBackendRequestProcessQuery>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ToplistBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::FormattedScalarFormulaRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::FormattedScalarFormulaRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestQ(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestLogQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestLogQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestApmQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestApmQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestNetworkQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestNetworkQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestRumQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestRumQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestSecurityQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestSecurityQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestProfileMetricsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestProfileMetricsQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestAuditQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestAuditQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ToplistBackendRequestProcessQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ToplistBackendRequest::ToplistBackendRequestProcessQuery(_v));
            }
        }

        return Ok(ToplistBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
