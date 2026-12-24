// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Topology Map Data Observability Lineage Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TopologyMapDataObservabilityLineageQuery {
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source:
        crate::datadogV1_20270101::model::TopologyMapDataObservabilityLineageQueryDataSource,
    /// Max number of downstream hops to render from the anchor. Undefined falls back to the default limit (10 currently).
    #[serde(rename = "downstream_depth")]
    pub downstream_depth: Option<f64>,
    /// List of platform/node-type identifiers to hide on the topology map (for example, `"snowflake/database_table"` or `"dbt/dbt_model"`). When omitted, no node types are hidden.
    #[serde(rename = "hidden_platforms_filter")]
    pub hidden_platforms_filter: Option<Vec<String>>,
    /// Query string for filtering and anchoring lineage graph nodes.
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// Node-type schema IDs selected via the Group by control. Undefined means defaults derived from the hierarchy.
    #[serde(rename = "selected_node_types")]
    pub selected_node_types: Option<Vec<String>>,
    /// Max number of upstream hops to render from the anchor. Undefined falls back to the default limit (10 currently).
    #[serde(rename = "upstream_depth")]
    pub upstream_depth: Option<f64>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TopologyMapDataObservabilityLineageQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::TopologyMapDataObservabilityLineageQueryDataSource,
        query_string: String,
    ) -> TopologyMapDataObservabilityLineageQuery {
        TopologyMapDataObservabilityLineageQuery {
            data_source,
            downstream_depth: None,
            hidden_platforms_filter: None,
            query_string,
            selected_node_types: None,
            upstream_depth: None,
            _unparsed: false,
        }
    }

    pub fn downstream_depth(mut self, value: f64) -> Self {
        self.downstream_depth = Some(value);
        self
    }

    pub fn hidden_platforms_filter(mut self, value: Vec<String>) -> Self {
        self.hidden_platforms_filter = Some(value);
        self
    }

    pub fn selected_node_types(mut self, value: Vec<String>) -> Self {
        self.selected_node_types = Some(value);
        self
    }

    pub fn upstream_depth(mut self, value: f64) -> Self {
        self.upstream_depth = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for TopologyMapDataObservabilityLineageQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TopologyMapDataObservabilityLineageQueryVisitor;
        impl<'a> Visitor<'a> for TopologyMapDataObservabilityLineageQueryVisitor {
            type Value = TopologyMapDataObservabilityLineageQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<crate::datadogV1_20270101::model::TopologyMapDataObservabilityLineageQueryDataSource> = None;
                let mut downstream_depth: Option<f64> = None;
                let mut hidden_platforms_filter: Option<Vec<String>> = None;
                let mut query_string: Option<String> = None;
                let mut selected_node_types: Option<Vec<String>> = None;
                let mut upstream_depth: Option<f64> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::TopologyMapDataObservabilityLineageQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "downstream_depth" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            downstream_depth =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "hidden_platforms_filter" => {
                            if v.is_null() {
                                continue;
                            }
                            hidden_platforms_filter =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "selected_node_types" => {
                            if v.is_null() {
                                continue;
                            }
                            selected_node_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "upstream_depth" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            upstream_depth =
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

                let content = TopologyMapDataObservabilityLineageQuery {
                    data_source,
                    downstream_depth,
                    hidden_platforms_filter,
                    query_string,
                    selected_node_types,
                    upstream_depth,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TopologyMapDataObservabilityLineageQueryVisitor)
    }
}
