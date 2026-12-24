// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A list query representing the result of augmenting one source query (base_query) by another query (augment_query)
/// This query type represents performing a data join and then listing out the result rows
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ListAugmentedQuery {
    /// Queries which can be used within the composite queries API as sub-queries
    /// These can be used as the right side of a joined query
    /// For example, a filter_query or an augment_query
    #[serde(rename = "augment_query")]
    pub augment_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
    /// Query types which can be used as base queries in the composite queries API
    /// These can be used as the left side of a joined query, which this API calls the base_query
    #[serde(rename = "base_query")]
    pub base_query: crate::datadogV1_20270101::model::CompositeSourceBaseQuery,
    /// Used to support view-in-context on the events stream
    #[serde(rename = "context")]
    pub context: Option<crate::datadogV1_20270101::model::EventsContext>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::ListAugmentedQueryDataSource,
    /// Join condition for an augmented dataset query.
    #[serde(rename = "join_condition")]
    pub join_condition: crate::datadogV1_20270101::model::AugmentedQueryJoinCondition,
    /// Name.
    #[serde(rename = "name")]
    pub name: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ListAugmentedQuery {
    pub fn new(
        augment_query: crate::datadogV1_20270101::model::CompositeSourceSubQuery,
        base_query: crate::datadogV1_20270101::model::CompositeSourceBaseQuery,
        data_source: crate::datadogV1_20270101::model::ListAugmentedQueryDataSource,
        join_condition: crate::datadogV1_20270101::model::AugmentedQueryJoinCondition,
        name: String,
    ) -> ListAugmentedQuery {
        ListAugmentedQuery {
            augment_query,
            base_query,
            context: None,
            data_source,
            join_condition,
            name,
            _unparsed: false,
        }
    }

    pub fn context(mut self, value: crate::datadogV1_20270101::model::EventsContext) -> Self {
        self.context = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ListAugmentedQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ListAugmentedQueryVisitor;
        impl<'a> Visitor<'a> for ListAugmentedQueryVisitor {
            type Value = ListAugmentedQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut augment_query: Option<
                    crate::datadogV1_20270101::model::CompositeSourceSubQuery,
                > = None;
                let mut base_query: Option<
                    crate::datadogV1_20270101::model::CompositeSourceBaseQuery,
                > = None;
                let mut context: Option<crate::datadogV1_20270101::model::EventsContext> = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::ListAugmentedQueryDataSource,
                > = None;
                let mut join_condition: Option<
                    crate::datadogV1_20270101::model::AugmentedQueryJoinCondition,
                > = None;
                let mut name: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "augment_query" => {
                            augment_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _augment_query) = augment_query {
                                match _augment_query {
                                    crate::datadogV1_20270101::model::CompositeSourceSubQuery::UnparsedObject(_augment_query) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "base_query" => {
                            base_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _base_query) = base_query {
                                match _base_query {
                                    crate::datadogV1_20270101::model::CompositeSourceBaseQuery::UnparsedObject(_base_query) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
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
                                    crate::datadogV1_20270101::model::ListAugmentedQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "join_condition" => {
                            join_condition =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let augment_query =
                    augment_query.ok_or_else(|| M::Error::missing_field("augment_query"))?;
                let base_query = base_query.ok_or_else(|| M::Error::missing_field("base_query"))?;
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let join_condition =
                    join_condition.ok_or_else(|| M::Error::missing_field("join_condition"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = ListAugmentedQuery {
                    augment_query,
                    base_query,
                    context,
                    data_source,
                    join_condition,
                    name,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ListAugmentedQueryVisitor)
    }
}
