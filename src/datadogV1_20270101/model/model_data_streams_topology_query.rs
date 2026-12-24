// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data Streams Topology Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DataStreamsTopologyQuery {
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::DataStreamsTopologyQueryDataSource,
    /// Env and hostGroup selections (supports multiple selections).
    #[serde(rename = "filters")]
    pub filters: Vec<String>,
    /// Query string used to filter results. An empty string matches all entries.
    #[serde(rename = "query_string")]
    pub query_string: Option<String>,
    /// APM service name.
    #[serde(rename = "service")]
    pub service: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DataStreamsTopologyQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::DataStreamsTopologyQueryDataSource,
        filters: Vec<String>,
    ) -> DataStreamsTopologyQuery {
        DataStreamsTopologyQuery {
            data_source,
            filters,
            query_string: None,
            service: None,
            _unparsed: false,
        }
    }

    pub fn query_string(mut self, value: String) -> Self {
        self.query_string = Some(value);
        self
    }

    pub fn service(mut self, value: String) -> Self {
        self.service = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DataStreamsTopologyQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DataStreamsTopologyQueryVisitor;
        impl<'a> Visitor<'a> for DataStreamsTopologyQueryVisitor {
            type Value = DataStreamsTopologyQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::DataStreamsTopologyQueryDataSource,
                > = None;
                let mut filters: Option<Vec<String>> = None;
                let mut query_string: Option<String> = None;
                let mut service: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::DataStreamsTopologyQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "filters" => {
                            filters = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            if v.is_null() {
                                continue;
                            }
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "service" => {
                            if v.is_null() {
                                continue;
                            }
                            service = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let filters = filters.ok_or_else(|| M::Error::missing_field("filters"))?;

                let content = DataStreamsTopologyQuery {
                    data_source,
                    filters,
                    query_string,
                    service,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DataStreamsTopologyQueryVisitor)
    }
}
