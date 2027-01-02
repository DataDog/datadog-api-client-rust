// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Defines a histogram-of-points query over an events platform track
/// This returns a histogram that counts the number of raw events that fall into each histogram value bucket, based on the values of the facet used in the 'compute' aggregation
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventsHistogramRequest {
    /// Widget Number Format.
    #[serde(rename = "number_format")]
    pub number_format: Option<crate::datadogV1_20270101::model::WidgetNumberFormat>,
    /// Formula Events Query.
    #[serde(rename = "query")]
    pub query: crate::datadogV1_20270101::model::FormulaEventsQuery,
    /// Histogram request type discriminator.
    #[serde(rename = "request_type")]
    pub request_type: crate::datadogV1_20270101::model::HistogramRequestType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventsHistogramRequest {
    pub fn new(
        query: crate::datadogV1_20270101::model::FormulaEventsQuery,
        request_type: crate::datadogV1_20270101::model::HistogramRequestType,
    ) -> EventsHistogramRequest {
        EventsHistogramRequest {
            number_format: None,
            query,
            request_type,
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
}

impl<'de> Deserialize<'de> for EventsHistogramRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventsHistogramRequestVisitor;
        impl<'a> Visitor<'a> for EventsHistogramRequestVisitor {
            type Value = EventsHistogramRequest;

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
                let mut query: Option<crate::datadogV1_20270101::model::FormulaEventsQuery> = None;
                let mut request_type: Option<
                    crate::datadogV1_20270101::model::HistogramRequestType,
                > = None;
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

                let content = EventsHistogramRequest {
                    number_format,
                    query,
                    request_type,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventsHistogramRequestVisitor)
    }
}
