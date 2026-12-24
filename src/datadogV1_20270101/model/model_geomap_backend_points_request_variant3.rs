// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Geomap Backend Points Request Variant3.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GeomapBackendPointsRequestVariant3 {
    /// Columns to display.
    #[serde(rename = "columns")]
    pub columns: Vec<crate::datadogV1_20270101::model::ListStreamColumn>,
    /// Threshold (numeric) conditional formatting rules may be used by the regions layer or the points layer.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>>,
    /// Product Analytics Stream Query.
    #[serde(rename = "query")]
    pub query: crate::datadogV1_20270101::model::ProductAnalyticsStreamQuery,
    /// Event list response format discriminator.
    #[serde(rename = "response_format")]
    pub response_format: crate::datadogV1_20270101::model::ListStreamResponseFormat,
    /// Geomap Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::GeomapRequestStyle>,
    /// Text formatting rules may be used by the points layer.
    #[serde(rename = "text_formats")]
    pub text_formats: Option<Vec<crate::datadogV1_20270101::model::TextFormattingRule>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GeomapBackendPointsRequestVariant3 {
    pub fn new(
        columns: Vec<crate::datadogV1_20270101::model::ListStreamColumn>,
        query: crate::datadogV1_20270101::model::ProductAnalyticsStreamQuery,
        response_format: crate::datadogV1_20270101::model::ListStreamResponseFormat,
    ) -> GeomapBackendPointsRequestVariant3 {
        GeomapBackendPointsRequestVariant3 {
            columns,
            conditional_formats: None,
            query,
            response_format,
            style: None,
            text_formats: None,
            _unparsed: false,
        }
    }

    pub fn conditional_formats(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
    ) -> Self {
        self.conditional_formats = Some(value);
        self
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::GeomapRequestStyle) -> Self {
        self.style = Some(value);
        self
    }

    pub fn text_formats(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::TextFormattingRule>,
    ) -> Self {
        self.text_formats = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for GeomapBackendPointsRequestVariant3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GeomapBackendPointsRequestVariant3Visitor;
        impl<'a> Visitor<'a> for GeomapBackendPointsRequestVariant3Visitor {
            type Value = GeomapBackendPointsRequestVariant3;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut columns: Option<Vec<crate::datadogV1_20270101::model::ListStreamColumn>> =
                    None;
                let mut conditional_formats: Option<
                    Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
                > = None;
                let mut query: Option<
                    crate::datadogV1_20270101::model::ProductAnalyticsStreamQuery,
                > = None;
                let mut response_format: Option<
                    crate::datadogV1_20270101::model::ListStreamResponseFormat,
                > = None;
                let mut style: Option<crate::datadogV1_20270101::model::GeomapRequestStyle> = None;
                let mut text_formats: Option<
                    Vec<crate::datadogV1_20270101::model::TextFormattingRule>,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "columns" => {
                            columns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "response_format" => {
                            response_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _response_format) = response_format {
                                match _response_format {
                                    crate::datadogV1_20270101::model::ListStreamResponseFormat::UnparsedObject(_response_format) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "style" => {
                            if v.is_null() {
                                continue;
                            }
                            style = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let columns = columns.ok_or_else(|| M::Error::missing_field("columns"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let response_format =
                    response_format.ok_or_else(|| M::Error::missing_field("response_format"))?;

                let content = GeomapBackendPointsRequestVariant3 {
                    columns,
                    conditional_formats,
                    query,
                    response_format,
                    style,
                    text_formats,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GeomapBackendPointsRequestVariant3Visitor)
    }
}
