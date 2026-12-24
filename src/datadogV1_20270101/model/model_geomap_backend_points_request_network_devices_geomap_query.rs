// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Geomap Backend Points Request Network Devices Geomap Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
    /// Network Devices Data Source Name.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::NetworkDevicesDataSourceName,
    /// Query string used to filter results.
    #[serde(rename = "query_string")]
    pub query_string: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::NetworkDevicesDataSourceName,
        query_string: String,
    ) -> GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
        GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
            data_source,
            query_string,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GeomapBackendPointsRequestNetworkDevicesGeomapQueryVisitor;
        impl<'a> Visitor<'a> for GeomapBackendPointsRequestNetworkDevicesGeomapQueryVisitor {
            type Value = GeomapBackendPointsRequestNetworkDevicesGeomapQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::NetworkDevicesDataSourceName,
                > = None;
                let mut query_string: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::NetworkDevicesDataSourceName::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;

                let content = GeomapBackendPointsRequestNetworkDevicesGeomapQuery {
                    data_source,
                    query_string,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GeomapBackendPointsRequestNetworkDevicesGeomapQueryVisitor)
    }
}
