// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Table Formula Formula.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TableFormulaFormula {
    /// Optional human-readable display alias.
    #[serde(rename = "alias")]
    pub alias: Option<String>,
    /// Table Formula Formula Cell Display Mode.
    #[serde(rename = "cell_display_mode")]
    pub cell_display_mode:
        Option<crate::datadogV1_20270101::model::TableFormulaFormulaCellDisplayMode>,
    /// Cell display mode options.
    #[serde(rename = "cell_display_mode_options")]
    pub cell_display_mode_options: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Conditional formatting rules: either a list of threshold rules or a single range formatting rule.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<crate::datadogV1_20270101::model::ConditionalFormats>,
    /// String expression built from queries, formulas, and functions.
    #[serde(rename = "formula")]
    pub formula: String,
    /// Options for limiting results returned.
    #[serde(rename = "limit")]
    pub limit: Option<crate::datadogV1_20270101::model::WidgetFormulaLimit>,
    /// Widget Number Format.
    #[serde(rename = "number_format")]
    pub number_format: Option<crate::datadogV1_20270101::model::WidgetNumberFormat>,
    /// Widget Formula Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::WidgetFormulaStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TableFormulaFormula {
    pub fn new(formula: String) -> TableFormulaFormula {
        TableFormulaFormula {
            alias: None,
            cell_display_mode: None,
            cell_display_mode_options: None,
            conditional_formats: None,
            formula,
            limit: None,
            number_format: None,
            style: None,
            _unparsed: false,
        }
    }

    pub fn alias(mut self, value: String) -> Self {
        self.alias = Some(value);
        self
    }

    pub fn cell_display_mode(
        mut self,
        value: crate::datadogV1_20270101::model::TableFormulaFormulaCellDisplayMode,
    ) -> Self {
        self.cell_display_mode = Some(value);
        self
    }

    pub fn cell_display_mode_options(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.cell_display_mode_options = Some(value);
        self
    }

    pub fn conditional_formats(
        mut self,
        value: crate::datadogV1_20270101::model::ConditionalFormats,
    ) -> Self {
        self.conditional_formats = Some(value);
        self
    }

    pub fn limit(mut self, value: crate::datadogV1_20270101::model::WidgetFormulaLimit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn number_format(
        mut self,
        value: crate::datadogV1_20270101::model::WidgetNumberFormat,
    ) -> Self {
        self.number_format = Some(value);
        self
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::WidgetFormulaStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for TableFormulaFormula {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TableFormulaFormulaVisitor;
        impl<'a> Visitor<'a> for TableFormulaFormulaVisitor {
            type Value = TableFormulaFormula;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut alias: Option<String> = None;
                let mut cell_display_mode: Option<
                    crate::datadogV1_20270101::model::TableFormulaFormulaCellDisplayMode,
                > = None;
                let mut cell_display_mode_options: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut conditional_formats: Option<
                    crate::datadogV1_20270101::model::ConditionalFormats,
                > = None;
                let mut formula: Option<String> = None;
                let mut limit: Option<crate::datadogV1_20270101::model::WidgetFormulaLimit> = None;
                let mut number_format: Option<
                    crate::datadogV1_20270101::model::WidgetNumberFormat,
                > = None;
                let mut style: Option<crate::datadogV1_20270101::model::WidgetFormulaStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "alias" => {
                            if v.is_null() {
                                continue;
                            }
                            alias = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cell_display_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            cell_display_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _cell_display_mode) = cell_display_mode {
                                match _cell_display_mode {
                                    crate::datadogV1_20270101::model::TableFormulaFormulaCellDisplayMode::UnparsedObject(_cell_display_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "cell_display_mode_options" => {
                            if v.is_null() {
                                continue;
                            }
                            cell_display_mode_options =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _conditional_formats) = conditional_formats {
                                match _conditional_formats {
                                    crate::datadogV1_20270101::model::ConditionalFormats::UnparsedObject(_conditional_formats) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "formula" => {
                            formula = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "limit" => {
                            if v.is_null() {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "number_format" => {
                            if v.is_null() {
                                continue;
                            }
                            number_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let formula = formula.ok_or_else(|| M::Error::missing_field("formula"))?;

                let content = TableFormulaFormula {
                    alias,
                    cell_display_mode,
                    cell_display_mode_options,
                    conditional_formats,
                    formula,
                    limit,
                    number_format,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TableFormulaFormulaVisitor)
    }
}
