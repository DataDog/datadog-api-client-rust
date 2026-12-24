// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Query Value Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum QueryValueBackendRequest {
    QueryValueBackendRequestFormula(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestFormula>,
    ),
    QueryValueBackendRequestQ(Box<crate::datadogV1_20270101::model::QueryValueBackendRequestQ>),
    QueryValueBackendRequestLogQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestLogQuery>,
    ),
    QueryValueBackendRequestApmQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestApmQuery>,
    ),
    QueryValueBackendRequestNetworkQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestNetworkQuery>,
    ),
    QueryValueBackendRequestRumQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestRumQuery>,
    ),
    QueryValueBackendRequestSecurityQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestSecurityQuery>,
    ),
    QueryValueBackendRequestEventQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestEventQuery>,
    ),
    QueryValueBackendRequestProfileMetricsQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestProfileMetricsQuery>,
    ),
    QueryValueBackendRequestAuditQuery(
        Box<crate::datadogV1_20270101::model::QueryValueBackendRequestAuditQuery>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for QueryValueBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestFormula(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestQ(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestLogQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestLogQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestApmQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestApmQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestNetworkQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestNetworkQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestRumQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestRumQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestSecurityQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestSecurityQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestProfileMetricsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    QueryValueBackendRequest::QueryValueBackendRequestProfileMetricsQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryValueBackendRequestAuditQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryValueBackendRequest::QueryValueBackendRequestAuditQuery(_v));
            }
        }

        return Ok(QueryValueBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
