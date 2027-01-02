// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Formula And Function Event Query Group By Fields.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FormulaAndFunctionEventQueryGroupByFields {
    /// Fields.
    #[serde(rename = "fields")]
    pub fields: Vec<String>,
    /// Limit.
    #[serde(rename = "limit")]
    pub limit: Option<f64>,
    /// Whether to exclude "N/A" groups aggregating all events which are missing the grouping facet
    #[serde(rename = "should_exclude_missing")]
    pub should_exclude_missing: Option<bool>,
    /// Formula And Function Event Query Group By Sort.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FormulaAndFunctionEventQueryGroupByFields {
    pub fn new(fields: Vec<String>) -> FormulaAndFunctionEventQueryGroupByFields {
        FormulaAndFunctionEventQueryGroupByFields {
            fields,
            limit: None,
            should_exclude_missing: None,
            sort: None,
            _unparsed: false,
        }
    }

    pub fn limit(mut self, value: f64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn should_exclude_missing(mut self, value: bool) -> Self {
        self.should_exclude_missing = Some(value);
        self
    }

    pub fn sort(
        mut self,
        value: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort,
    ) -> Self {
        self.sort = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for FormulaAndFunctionEventQueryGroupByFields {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FormulaAndFunctionEventQueryGroupByFieldsVisitor;
        impl<'a> Visitor<'a> for FormulaAndFunctionEventQueryGroupByFieldsVisitor {
            type Value = FormulaAndFunctionEventQueryGroupByFields;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut fields: Option<Vec<String>> = None;
                let mut limit: Option<f64> = None;
                let mut should_exclude_missing: Option<bool> = None;
                let mut sort: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "fields" => {
                            fields = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "limit" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "should_exclude_missing" => {
                            if v.is_null() {
                                continue;
                            }
                            should_exclude_missing =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let fields = fields.ok_or_else(|| M::Error::missing_field("fields"))?;

                let content = FormulaAndFunctionEventQueryGroupByFields {
                    fields,
                    limit,
                    should_exclude_missing,
                    sort,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FormulaAndFunctionEventQueryGroupByFieldsVisitor)
    }
}
