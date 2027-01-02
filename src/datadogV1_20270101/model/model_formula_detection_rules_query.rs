// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Formula Detection Rules Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FormulaDetectionRulesQuery {
    /// Formula And Function Event Query Definition Compute.
    #[serde(rename = "compute")]
    pub compute: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionCompute,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::FormulaDetectionRulesQueryDataSource,
    /// Formula And Function Event Query Group By Config.
    #[serde(rename = "group_by")]
    pub group_by:
        Option<crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupByConfig>,
    /// the variable name that will be used in a formula
    #[serde(rename = "name")]
    pub name: String,
    /// Search query configuration for events-platform queries.
    #[serde(rename = "search")]
    pub search: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionSearch,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FormulaDetectionRulesQuery {
    pub fn new(
        compute: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionCompute,
        data_source: crate::datadogV1_20270101::model::FormulaDetectionRulesQueryDataSource,
        name: String,
        search: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionSearch,
    ) -> FormulaDetectionRulesQuery {
        FormulaDetectionRulesQuery {
            compute,
            data_source,
            group_by: None,
            name,
            search,
            _unparsed: false,
        }
    }

    pub fn group_by(
        mut self,
        value: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupByConfig,
    ) -> Self {
        self.group_by = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for FormulaDetectionRulesQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FormulaDetectionRulesQueryVisitor;
        impl<'a> Visitor<'a> for FormulaDetectionRulesQueryVisitor {
            type Value = FormulaDetectionRulesQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut compute: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionCompute,
                > = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::FormulaDetectionRulesQueryDataSource,
                > = None;
                let mut group_by: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupByConfig,
                > = None;
                let mut name: Option<String> = None;
                let mut search: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryDefinitionSearch,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "compute" => {
                            compute = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::FormulaDetectionRulesQueryDataSource::UnparsedObject(_data_source) => {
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
                            if let Some(ref _group_by) = group_by {
                                match _group_by {
                                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupByConfig::UnparsedObject(_group_by) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "search" => {
                            search = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let compute = compute.ok_or_else(|| M::Error::missing_field("compute"))?;
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let search = search.ok_or_else(|| M::Error::missing_field("search"))?;

                let content = FormulaDetectionRulesQuery {
                    compute,
                    data_source,
                    group_by,
                    name,
                    search,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FormulaDetectionRulesQueryVisitor)
    }
}
