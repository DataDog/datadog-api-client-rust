// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A list query representing the result of filtering one source query (base_query) by checking inclusion in the results from another query (filter_query)
/// This query type represents filtering the data and then listing out the results
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ListFilteredQuery {
    /// Query the events platform for a list of events - also supports optional aggregations
    #[serde(rename = "base_query")]
    pub base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
    /// Used to support view-in-context on the events stream
    #[serde(rename = "context")]
    pub context: Option<crate::datadogV1_20270101::model::EventsContext>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::ListFilteredQueryDataSource,
    /// Queries which can be used within the composite queries API as sub-queries
    /// These can be used as the right side of a joined query
    /// For example, a filter_query or an augment_query
    #[serde(rename = "filter_query")]
    pub filter_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
    /// Filters.
    #[serde(rename = "filters")]
    pub filters: Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
    /// Name.
    #[serde(rename = "name")]
    pub name: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ListFilteredQuery {
    pub fn new(
        base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
        data_source: crate::datadogV1_20270101::model::ListFilteredQueryDataSource,
        filter_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
        filters: Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
        name: String,
    ) -> ListFilteredQuery {
        ListFilteredQuery {
            base_query,
            context: None,
            data_source,
            filter_query,
            filters,
            name,
            _unparsed: false,
        }
    }

    pub fn context(mut self, value: crate::datadogV1_20270101::model::EventsContext) -> Self {
        self.context = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ListFilteredQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ListFilteredQueryVisitor;
        impl<'a> Visitor<'a> for ListFilteredQueryVisitor {
            type Value = ListFilteredQuery;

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
                let mut context: Option<crate::datadogV1_20270101::model::EventsContext> = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::ListFilteredQueryDataSource,
                > = None;
                let mut filter_query: Option<
                    crate::datadogV1_20270101::model::CompositeSourceSubQuery,
                > = None;
                let mut filters: Option<
                    Vec<crate::datadogV1_20270101::model::FilteredQueryFilterItem>,
                > = None;
                let mut name: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "base_query" => {
                            base_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "context" => {
                            if v.is_null() {
                                continue;
                            }
                            context = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::ListFilteredQueryDataSource::UnparsedObject(_data_source) => {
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
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let filter_query =
                    filter_query.ok_or_else(|| M::Error::missing_field("filter_query"))?;
                let filters = filters.ok_or_else(|| M::Error::missing_field("filters"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = ListFilteredQuery {
                    base_query,
                    context,
                    data_source,
                    filter_query,
                    filters,
                    name,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ListFilteredQueryVisitor)
    }
}
