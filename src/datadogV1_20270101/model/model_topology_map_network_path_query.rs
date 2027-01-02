// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Topology Map Network Path Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TopologyMapNetworkPathQuery {
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryDataSource,
    /// Group bys.
    #[serde(rename = "group_bys")]
    pub group_bys: Vec<String>,
    /// Latency thresholds for coloring edges by latency
    /// Currently supported values are [warning, critical]
    #[serde(rename = "latency_thresholds")]
    pub latency_thresholds: Vec<f64>,
    /// Events syntax query string used for topology map data fetching.
    /// At read time, the topology map combines this value with a query built
    /// from any pinned `test_ids`.
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// Test ids.
    #[serde(rename = "test_ids")]
    pub test_ids:
        Option<Vec<crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItem>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TopologyMapNetworkPathQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryDataSource,
        group_bys: Vec<String>,
        latency_thresholds: Vec<f64>,
        query_string: String,
    ) -> TopologyMapNetworkPathQuery {
        TopologyMapNetworkPathQuery {
            data_source,
            group_bys,
            latency_thresholds,
            query_string,
            test_ids: None,
            _unparsed: false,
        }
    }

    pub fn test_ids(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItem>,
    ) -> Self {
        self.test_ids = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for TopologyMapNetworkPathQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TopologyMapNetworkPathQueryVisitor;
        impl<'a> Visitor<'a> for TopologyMapNetworkPathQueryVisitor {
            type Value = TopologyMapNetworkPathQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryDataSource,
                > = None;
                let mut group_bys: Option<Vec<String>> = None;
                let mut latency_thresholds: Option<Vec<f64>> = None;
                let mut query_string: Option<String> = None;
                let mut test_ids: Option<
                    Vec<crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItem>,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "group_bys" => {
                            group_bys = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "latency_thresholds" => {
                            latency_thresholds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "test_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            test_ids = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let group_bys = group_bys.ok_or_else(|| M::Error::missing_field("group_bys"))?;
                let latency_thresholds = latency_thresholds
                    .ok_or_else(|| M::Error::missing_field("latency_thresholds"))?;
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;

                let content = TopologyMapNetworkPathQuery {
                    data_source,
                    group_bys,
                    latency_thresholds,
                    query_string,
                    test_ids,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TopologyMapNetworkPathQueryVisitor)
    }
}
