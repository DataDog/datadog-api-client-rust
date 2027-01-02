// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The backend does not allow `text_formats` on regions requests.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GeomapBackendRegionsRequest {
    GeomapBackendRegionsRequestFormula(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestFormula>,
    ),
    GeomapBackendRegionsRequestQ(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestQ>,
    ),
    GeomapBackendRegionsRequestLogQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestLogQuery>,
    ),
    GeomapBackendRegionsRequestApmQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestApmQuery>,
    ),
    GeomapBackendRegionsRequestNetworkQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestNetworkQuery>,
    ),
    GeomapBackendRegionsRequestRumQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestRumQuery>,
    ),
    GeomapBackendRegionsRequestSecurityQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestSecurityQuery>,
    ),
    GeomapBackendRegionsRequestEventQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestEventQuery>,
    ),
    GeomapBackendRegionsRequestProfileMetricsQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestProfileMetricsQuery>,
    ),
    GeomapBackendRegionsRequestAuditQuery(
        Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestAuditQuery>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for GeomapBackendRegionsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestFormula(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestQ(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestLogQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestLogQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestApmQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestApmQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestNetworkQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    GeomapBackendRegionsRequest::GeomapBackendRegionsRequestNetworkQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestRumQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestRumQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestSecurityQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    GeomapBackendRegionsRequest::GeomapBackendRegionsRequestSecurityQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestEventQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestEventQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestProfileMetricsQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    GeomapBackendRegionsRequest::GeomapBackendRegionsRequestProfileMetricsQuery(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendRegionsRequestAuditQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendRegionsRequest::GeomapBackendRegionsRequestAuditQuery(_v));
            }
        }

        return Ok(GeomapBackendRegionsRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
