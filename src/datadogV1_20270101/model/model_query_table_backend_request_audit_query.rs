// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Query Table Backend Request Audit Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct QueryTableBackendRequestAuditQuery {
    /// Widget Aggregator.
    #[serde(rename = "aggregator")]
    pub aggregator: Option<crate::datadogV1_20270101::model::WidgetAggregator>,
    /// The column name (defaults to the metric name).
    #[serde(rename = "alias")]
    pub alias: Option<String>,
    /// Log Query Definition.
    #[serde(rename = "audit_query")]
    pub audit_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    /// A list of display modes for each table column.
    #[serde(rename = "cell_display_mode")]
    pub cell_display_mode: Option<Vec<crate::datadogV1_20270101::model::CellDisplayModeOption>>,
    /// Conditional formatting rules.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>>,
    /// For metric queries, the number of lines to show in the table. Only one request should have this property.
    #[serde(rename = "limit")]
    pub limit: Option<f64>,
    /// Query Sort Order.
    #[serde(rename = "order")]
    pub order: Option<crate::datadogV1_20270101::model::QuerySortOrder>,
    /// List of text formats for columns produced by tags.
    #[serde(rename = "text_formats")]
    pub text_formats: Option<Vec<Vec<crate::datadogV1_20270101::model::TextFormattingRule>>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl QueryTableBackendRequestAuditQuery {
    pub fn new(
        audit_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    ) -> QueryTableBackendRequestAuditQuery {
        QueryTableBackendRequestAuditQuery {
            aggregator: None,
            alias: None,
            audit_query,
            cell_display_mode: None,
            conditional_formats: None,
            limit: None,
            order: None,
            text_formats: None,
            _unparsed: false,
        }
    }

    pub fn aggregator(mut self, value: crate::datadogV1_20270101::model::WidgetAggregator) -> Self {
        self.aggregator = Some(value);
        self
    }

    pub fn alias(mut self, value: String) -> Self {
        self.alias = Some(value);
        self
    }

    pub fn cell_display_mode(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::CellDisplayModeOption>,
    ) -> Self {
        self.cell_display_mode = Some(value);
        self
    }

    pub fn conditional_formats(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
    ) -> Self {
        self.conditional_formats = Some(value);
        self
    }

    pub fn limit(mut self, value: f64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn order(mut self, value: crate::datadogV1_20270101::model::QuerySortOrder) -> Self {
        self.order = Some(value);
        self
    }

    pub fn text_formats(
        mut self,
        value: Vec<Vec<crate::datadogV1_20270101::model::TextFormattingRule>>,
    ) -> Self {
        self.text_formats = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for QueryTableBackendRequestAuditQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct QueryTableBackendRequestAuditQueryVisitor;
        impl<'a> Visitor<'a> for QueryTableBackendRequestAuditQueryVisitor {
            type Value = QueryTableBackendRequestAuditQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregator: Option<crate::datadogV1_20270101::model::WidgetAggregator> =
                    None;
                let mut alias: Option<String> = None;
                let mut audit_query: Option<crate::datadogV1_20270101::model::LogQueryDefinition> =
                    None;
                let mut cell_display_mode: Option<
                    Vec<crate::datadogV1_20270101::model::CellDisplayModeOption>,
                > = None;
                let mut conditional_formats: Option<
                    Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
                > = None;
                let mut limit: Option<f64> = None;
                let mut order: Option<crate::datadogV1_20270101::model::QuerySortOrder> = None;
                let mut text_formats: Option<
                    Vec<Vec<crate::datadogV1_20270101::model::TextFormattingRule>>,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregator" => {
                            if v.is_null() {
                                continue;
                            }
                            aggregator = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _aggregator) = aggregator {
                                match _aggregator {
                                    crate::datadogV1_20270101::model::WidgetAggregator::UnparsedObject(_aggregator) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "alias" => {
                            if v.is_null() {
                                continue;
                            }
                            alias = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "audit_query" => {
                            audit_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cell_display_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            cell_display_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "limit" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "order" => {
                            if v.is_null() {
                                continue;
                            }
                            order = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _order) = order {
                                match _order {
                                    crate::datadogV1_20270101::model::QuerySortOrder::UnparsedObject(_order) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "text_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            text_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let audit_query =
                    audit_query.ok_or_else(|| M::Error::missing_field("audit_query"))?;

                let content = QueryTableBackendRequestAuditQuery {
                    aggregator,
                    alias,
                    audit_query,
                    cell_display_mode,
                    conditional_formats,
                    limit,
                    order,
                    text_formats,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(QueryTableBackendRequestAuditQueryVisitor)
    }
}
