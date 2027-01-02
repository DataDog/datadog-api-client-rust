// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Query a reference table for rows with optional aggregation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CompositeReferentialDataQuery {
    /// columns to select from the table. The default when nothing is specified is 'SELECT *'
    #[serde(rename = "columns")]
    pub columns: Option<Vec<crate::datadogV1_20270101::model::ListColumn>>,
    /// Aggregation computation configuration.
    #[serde(rename = "compute")]
    pub compute:
        Option<Vec<crate::datadogV1_20270101::model::CompositeReferentialDataQueryComputeItem>>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::CompositeReferentialDataQueryDataSource,
    /// Grouping rules for aggregating results.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<String>>,
    /// Name for this query when used in formulas
    #[serde(rename = "name")]
    pub name: String,
    /// A query string used to filter the table to a subset of its rows.
    /// This string would use the events-platform search grammar and the filter semantics would match that of the events filter system.
    #[serde(rename = "query_filter")]
    pub query_filter: Option<String>,
    /// Table name.
    #[serde(rename = "table_name")]
    pub table_name: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CompositeReferentialDataQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::CompositeReferentialDataQueryDataSource,
        name: String,
        table_name: String,
    ) -> CompositeReferentialDataQuery {
        CompositeReferentialDataQuery {
            columns: None,
            compute: None,
            data_source,
            group_by: None,
            name,
            query_filter: None,
            table_name,
            _unparsed: false,
        }
    }

    pub fn columns(mut self, value: Vec<crate::datadogV1_20270101::model::ListColumn>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn compute(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::CompositeReferentialDataQueryComputeItem>,
    ) -> Self {
        self.compute = Some(value);
        self
    }

    pub fn group_by(mut self, value: Vec<String>) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn query_filter(mut self, value: String) -> Self {
        self.query_filter = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for CompositeReferentialDataQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CompositeReferentialDataQueryVisitor;
        impl<'a> Visitor<'a> for CompositeReferentialDataQueryVisitor {
            type Value = CompositeReferentialDataQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut columns: Option<Vec<crate::datadogV1_20270101::model::ListColumn>> = None;
                let mut compute: Option<
                    Vec<crate::datadogV1_20270101::model::CompositeReferentialDataQueryComputeItem>,
                > = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::CompositeReferentialDataQueryDataSource,
                > = None;
                let mut group_by: Option<Vec<String>> = None;
                let mut name: Option<String> = None;
                let mut query_filter: Option<String> = None;
                let mut table_name: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "columns" => {
                            if v.is_null() {
                                continue;
                            }
                            columns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "compute" => {
                            if v.is_null() {
                                continue;
                            }
                            compute = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::CompositeReferentialDataQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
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
                        "query_filter" => {
                            if v.is_null() {
                                continue;
                            }
                            query_filter =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "table_name" => {
                            table_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let table_name = table_name.ok_or_else(|| M::Error::missing_field("table_name"))?;

                let content = CompositeReferentialDataQuery {
                    columns,
                    compute,
                    data_source,
                    group_by,
                    name,
                    query_filter,
                    table_name,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CompositeReferentialDataQueryVisitor)
    }
}
