// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Distribution Backend Request Formula.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistributionBackendRequestFormula {
    /// List of formulas that operate on queries.
    #[serde(rename = "formulas")]
    pub formulas: Option<Vec<crate::datadogV1_20270101::model::WidgetFormula>>,
    /// Array of formula queries, used in the formulas request to run multiple queries before operating on their results
    #[serde(rename = "queries")]
    pub queries: Vec<crate::datadogV1_20270101::model::FormulaAndFunctionQueryDefinition>,
    /// Scalar response format discriminator.
    #[serde(rename = "response_format")]
    pub response_format: crate::datadogV1_20270101::model::FormulaAndFunctionResponseFormatScalar,
    /// Scalar Formula Sort.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV1_20270101::model::ScalarFormulaSort>,
    /// Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::RequestStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DistributionBackendRequestFormula {
    pub fn new(
        queries: Vec<crate::datadogV1_20270101::model::FormulaAndFunctionQueryDefinition>,
        response_format: crate::datadogV1_20270101::model::FormulaAndFunctionResponseFormatScalar,
    ) -> DistributionBackendRequestFormula {
        DistributionBackendRequestFormula {
            formulas: None,
            queries,
            response_format,
            sort: None,
            style: None,
            _unparsed: false,
        }
    }

    pub fn formulas(mut self, value: Vec<crate::datadogV1_20270101::model::WidgetFormula>) -> Self {
        self.formulas = Some(value);
        self
    }

    pub fn sort(mut self, value: crate::datadogV1_20270101::model::ScalarFormulaSort) -> Self {
        self.sort = Some(value);
        self
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::RequestStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DistributionBackendRequestFormula {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DistributionBackendRequestFormulaVisitor;
        impl<'a> Visitor<'a> for DistributionBackendRequestFormulaVisitor {
            type Value = DistributionBackendRequestFormula;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut formulas: Option<Vec<crate::datadogV1_20270101::model::WidgetFormula>> =
                    None;
                let mut queries: Option<
                    Vec<crate::datadogV1_20270101::model::FormulaAndFunctionQueryDefinition>,
                > = None;
                let mut response_format: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionResponseFormatScalar,
                > = None;
                let mut sort: Option<crate::datadogV1_20270101::model::ScalarFormulaSort> = None;
                let mut style: Option<crate::datadogV1_20270101::model::RequestStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "formulas" => {
                            if v.is_null() {
                                continue;
                            }
                            formulas = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "queries" => {
                            queries = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "response_format" => {
                            response_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _response_format) = response_format {
                                match _response_format {
                                    crate::datadogV1_20270101::model::FormulaAndFunctionResponseFormatScalar::UnparsedObject(_response_format) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "style" => {
                            if v.is_null() {
                                continue;
                            }
                            style = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let queries = queries.ok_or_else(|| M::Error::missing_field("queries"))?;
                let response_format =
                    response_format.ok_or_else(|| M::Error::missing_field("response_format"))?;

                let content = DistributionBackendRequestFormula {
                    formulas,
                    queries,
                    response_format,
                    sort,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DistributionBackendRequestFormulaVisitor)
    }
}
