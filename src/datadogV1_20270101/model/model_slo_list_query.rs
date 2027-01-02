// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Slo List Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SloListQuery {
    /// Slo List Query Display Mode.
    #[serde(rename = "display_mode")]
    pub display_mode: Option<crate::datadogV1_20270101::model::SloListQueryDisplayMode>,
    /// Limit.
    #[serde(rename = "limit")]
    pub limit: Option<f64>,
    /// Query string used to filter results.
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// Slo List Query Rollup.
    #[serde(rename = "rollup")]
    pub rollup: Option<crate::datadogV1_20270101::model::SloListQueryRollup>,
    /// Sorting configuration for the results.
    #[serde(rename = "sort")]
    pub sort: Option<Vec<crate::datadogV1_20270101::model::SortPair>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SloListQuery {
    pub fn new(query_string: String) -> SloListQuery {
        SloListQuery {
            display_mode: None,
            limit: None,
            query_string,
            rollup: None,
            sort: None,
            _unparsed: false,
        }
    }

    pub fn display_mode(
        mut self,
        value: crate::datadogV1_20270101::model::SloListQueryDisplayMode,
    ) -> Self {
        self.display_mode = Some(value);
        self
    }

    pub fn limit(mut self, value: f64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn rollup(mut self, value: crate::datadogV1_20270101::model::SloListQueryRollup) -> Self {
        self.rollup = Some(value);
        self
    }

    pub fn sort(mut self, value: Vec<crate::datadogV1_20270101::model::SortPair>) -> Self {
        self.sort = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for SloListQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SloListQueryVisitor;
        impl<'a> Visitor<'a> for SloListQueryVisitor {
            type Value = SloListQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut display_mode: Option<
                    crate::datadogV1_20270101::model::SloListQueryDisplayMode,
                > = None;
                let mut limit: Option<f64> = None;
                let mut query_string: Option<String> = None;
                let mut rollup: Option<crate::datadogV1_20270101::model::SloListQueryRollup> = None;
                let mut sort: Option<Vec<crate::datadogV1_20270101::model::SortPair>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "display_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            display_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _display_mode) = display_mode {
                                match _display_mode {
                                    crate::datadogV1_20270101::model::SloListQueryDisplayMode::UnparsedObject(_display_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "limit" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rollup" => {
                            if v.is_null() {
                                continue;
                            }
                            rollup = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;

                let content = SloListQuery {
                    display_mode,
                    limit,
                    query_string,
                    rollup,
                    sort,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SloListQueryVisitor)
    }
}
