// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Metrics histogram request with number formatting and widget style.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StyledMetricsHistogramRequest {
    /// Widget Number Format.
    #[serde(rename = "number_format")]
    pub number_format: Option<crate::datadogV1_20270101::model::WidgetNumberFormat>,
    /// Metrics query configuration for histogram requests.
    #[serde(rename = "query")]
    pub query: crate::datadogV1_20270101::model::MetricsHistogramQuery,
    /// Histogram request type discriminator.
    #[serde(rename = "request_type")]
    pub request_type: crate::datadogV1_20270101::model::HistogramRequestType,
    /// Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::RequestStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl StyledMetricsHistogramRequest {
    pub fn new(
        query: crate::datadogV1_20270101::model::MetricsHistogramQuery,
        request_type: crate::datadogV1_20270101::model::HistogramRequestType,
    ) -> StyledMetricsHistogramRequest {
        StyledMetricsHistogramRequest {
            number_format: None,
            query,
            request_type,
            style: None,
            _unparsed: false,
        }
    }

    pub fn number_format(
        mut self,
        value: crate::datadogV1_20270101::model::WidgetNumberFormat,
    ) -> Self {
        self.number_format = Some(value);
        self
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::RequestStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for StyledMetricsHistogramRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StyledMetricsHistogramRequestVisitor;
        impl<'a> Visitor<'a> for StyledMetricsHistogramRequestVisitor {
            type Value = StyledMetricsHistogramRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut number_format: Option<
                    crate::datadogV1_20270101::model::WidgetNumberFormat,
                > = None;
                let mut query: Option<crate::datadogV1_20270101::model::MetricsHistogramQuery> =
                    None;
                let mut request_type: Option<
                    crate::datadogV1_20270101::model::HistogramRequestType,
                > = None;
                let mut style: Option<crate::datadogV1_20270101::model::RequestStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "number_format" => {
                            if v.is_null() {
                                continue;
                            }
                            number_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "request_type" => {
                            request_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _request_type) = request_type {
                                match _request_type {
                                    crate::datadogV1_20270101::model::HistogramRequestType::UnparsedObject(_request_type) => {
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
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let request_type =
                    request_type.ok_or_else(|| M::Error::missing_field("request_type"))?;

                let content = StyledMetricsHistogramRequest {
                    number_format,
                    query,
                    request_type,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(StyledMetricsHistogramRequestVisitor)
    }
}
