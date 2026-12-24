// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Aggregate query results computed based on a filtered stream of data results.
/// This query type represents filtering the base_query using the filter_query, and then aggregating the resulting rows
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AggregateFilteredQuery {
    /// Query the events platform for a list of events - also supports optional aggregations
    #[serde(rename = "base_query")]
    pub base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
    /// Aggregations to compute over the data results from the filtered list.
    /// This is a required field for aggregate queries.
    #[serde(rename = "compute")]
    pub compute: Vec<crate::datadogV1_20270101::model::CompositeCompute>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::AggregateFilteredQueryDataSource,
    /// Queries which can be used within the composite queries API as sub-queries
    /// These can be used as the right side of a joined query
    /// For example, a filter_query or an augment_query
    #[serde(rename = "filter_query")]
    pub filter_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
    /// Filters.
    #[serde(rename = "filters")]
    pub filters: Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
    /// How to group the results of the aggregate query
    /// undefined or empty array means no grouping
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<crate::datadogV1_20270101::model::ProductAnalyticsGroupBy>>,
    /// Name.
    #[serde(rename = "name")]
    pub name: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AggregateFilteredQuery {
    pub fn new(
        base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
        compute: Vec<crate::datadogV1_20270101::model::CompositeCompute>,
        data_source: crate::datadogV1_20270101::model::AggregateFilteredQueryDataSource,
        filter_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
        filters: Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
        name: String,
    ) -> AggregateFilteredQuery {
        AggregateFilteredQuery {
            base_query,
            compute,
            data_source,
            filter_query,
            filters,
            group_by: None,
            name,
            _unparsed: false,
        }
    }

    pub fn group_by(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::ProductAnalyticsGroupBy>,
    ) -> Self {
        self.group_by = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for AggregateFilteredQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AggregateFilteredQueryVisitor;
        impl<'a> Visitor<'a> for AggregateFilteredQueryVisitor {
            type Value = AggregateFilteredQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut base_query: Option<
                    crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
                > = None;
                let mut compute: Option<Vec<crate::datadogV1_20270101::model::CompositeCompute>> =
                    None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::AggregateFilteredQueryDataSource,
                > = None;
                let mut filter_query: Option<
                    crate::datadogV1_20270101::model::CompositeSourceSubQuery,
                > = None;
                let mut filters: Option<
                    Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
                > = None;
                let mut group_by: Option<
                    Vec<crate::datadogV1_20270101::model::ProductAnalyticsGroupBy>,
                > = None;
                let mut name: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "base_query" => {
                            base_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "compute" => {
                            compute = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::AggregateFilteredQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "filter_query" => {
                            filter_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _filter_query) = filter_query {
                                match _filter_query {
                                    crate::datadogV1_20270101::model::CompositeSourceSubQuery::UnparsedObject(_filter_query) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "filters" => {
                            filters = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let base_query = base_query.ok_or_else(|| M::Error::missing_field("base_query"))?;
                let compute = compute.ok_or_else(|| M::Error::missing_field("compute"))?;
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let filter_query =
                    filter_query.ok_or_else(|| M::Error::missing_field("filter_query"))?;
                let filters = filters.ok_or_else(|| M::Error::missing_field("filters"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = AggregateFilteredQuery {
                    base_query,
                    compute,
                    data_source,
                    filter_query,
                    filters,
                    group_by,
                    name,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AggregateFilteredQueryVisitor)
    }
}
