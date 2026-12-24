// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Timeseries request using a legacy Process query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimeseriesWidgetProcessRequest {
    /// Widget Display Type.
    #[serde(rename = "display_type")]
    pub display_type: Option<crate::datadogV1_20270101::model::WidgetDisplayType>,
    /// Backend Request Metadata.
    #[serde(rename = "metadata")]
    pub metadata: Option<Vec<crate::datadogV1_20270101::model::TimeseriesWidgetExpressionAlias>>,
    /// On right yaxis.
    #[serde(rename = "on_right_yaxis")]
    pub on_right_yaxis: Option<bool>,
    /// Process Query Definition.
    #[serde(rename = "process_query")]
    pub process_query: crate::datadogV1_20270101::model::ProcessQueryDefinition,
    /// Timeseries Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::TimeseriesRequestStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimeseriesWidgetProcessRequest {
    pub fn new(
        process_query: crate::datadogV1_20270101::model::ProcessQueryDefinition,
    ) -> TimeseriesWidgetProcessRequest {
        TimeseriesWidgetProcessRequest {
            display_type: None,
            metadata: None,
            on_right_yaxis: None,
            process_query,
            style: None,
            _unparsed: false,
        }
    }

    pub fn display_type(
        mut self,
        value: crate::datadogV1_20270101::model::WidgetDisplayType,
    ) -> Self {
        self.display_type = Some(value);
        self
    }

    pub fn metadata(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::TimeseriesWidgetExpressionAlias>,
    ) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn on_right_yaxis(mut self, value: bool) -> Self {
        self.on_right_yaxis = Some(value);
        self
    }

    pub fn style(
        mut self,
        value: crate::datadogV1_20270101::model::TimeseriesRequestStyle,
    ) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for TimeseriesWidgetProcessRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimeseriesWidgetProcessRequestVisitor;
        impl<'a> Visitor<'a> for TimeseriesWidgetProcessRequestVisitor {
            type Value = TimeseriesWidgetProcessRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut display_type: Option<crate::datadogV1_20270101::model::WidgetDisplayType> =
                    None;
                let mut metadata: Option<
                    Vec<crate::datadogV1_20270101::model::TimeseriesWidgetExpressionAlias>,
                > = None;
                let mut on_right_yaxis: Option<bool> = None;
                let mut process_query: Option<
                    crate::datadogV1_20270101::model::ProcessQueryDefinition,
                > = None;
                let mut style: Option<crate::datadogV1_20270101::model::TimeseriesRequestStyle> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "display_type" => {
                            if v.is_null() {
                                continue;
                            }
                            display_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _display_type) = display_type {
                                match _display_type {
                                    crate::datadogV1_20270101::model::WidgetDisplayType::UnparsedObject(_display_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            metadata = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "on_right_yaxis" => {
                            if v.is_null() {
                                continue;
                            }
                            on_right_yaxis =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "process_query" => {
                            process_query =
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
                let process_query =
                    process_query.ok_or_else(|| M::Error::missing_field("process_query"))?;

                let content = TimeseriesWidgetProcessRequest {
                    display_type,
                    metadata,
                    on_right_yaxis,
                    process_query,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimeseriesWidgetProcessRequestVisitor)
    }
}
