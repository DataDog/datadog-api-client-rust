// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Query Table Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum QueryTableBackendRequest {
    QueryTableBackendRequestQ(Box<crate::datadogV1_20270101::model::QueryTableBackendRequestQ>),
    QueryTableBackendRequestLogQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestLogQuery>,
    ),
    QueryTableBackendRequestApmQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestApmQuery>,
    ),
    QueryTableBackendRequestNetworkQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestNetworkQuery>,
    ),
    QueryTableBackendRequestRumQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestRumQuery>,
    ),
    QueryTableBackendRequestSecurityQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestSecurityQuery>,
    ),
    QueryTableBackendRequestEventQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestEventQuery>,
    ),
    QueryTableBackendRequestProfileMetricsQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestProfileMetricsQuery>,
    ),
    QueryTableBackendRequestAuditQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestAuditQuery>,
    ),
    QueryTableBackendRequestApmStatsQuery(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestApmStatsQuery>,
    ),
    QueryTableBackendRequestTableFormula(
        Box<crate::datadogV1_20270101::model::QueryTableBackendRequestTableFormula>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for QueryTableBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestQ(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestLogQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestLogQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestApmQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestApmQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestNetworkQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestNetworkQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestRumQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestRumQuery(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestSecurityQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestSecurityQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestProfileMetricsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    QueryTableBackendRequest::QueryTableBackendRequestProfileMetricsQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestAuditQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestAuditQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestApmStatsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestApmStatsQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::QueryTableBackendRequestTableFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(QueryTableBackendRequest::QueryTableBackendRequestTableFormula(_v));
            }
        }

        return Ok(QueryTableBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
