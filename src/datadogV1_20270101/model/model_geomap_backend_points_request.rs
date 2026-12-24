// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Geomap Backend Points Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GeomapBackendPointsRequest {
    GeomapBackendPointsRequestVariant1(
        Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant1>,
    ),
    GeomapBackendPointsRequestVariant2(
        Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant2>,
    ),
    GeomapBackendPointsRequestVariant3(
        Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant3>,
    ),
    GeomapBackendPointsRequestNetworkDevicesGeomap(
        Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestNetworkDevicesGeomap>,
    ),
    GeomapBackendPointsRequestDataProjection(
        Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestDataProjection>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for GeomapBackendPointsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant1>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendPointsRequest::GeomapBackendPointsRequestVariant1(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant2>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendPointsRequest::GeomapBackendPointsRequestVariant2(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestVariant3>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(GeomapBackendPointsRequest::GeomapBackendPointsRequestVariant3(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestNetworkDevicesGeomap>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    GeomapBackendPointsRequest::GeomapBackendPointsRequestNetworkDevicesGeomap(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::GeomapBackendPointsRequestDataProjection>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    GeomapBackendPointsRequest::GeomapBackendPointsRequestDataProjection(_v),
                );
            }
        }

        return Ok(GeomapBackendPointsRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
