// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Axis configuration for the x-axis of a time series widget
/// A time series x-axis is a time scale, so none of the numeric-axis options on `Axis` apply
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimeseriesXAxis {
    /// Timeseries XAxis Date Format.
    #[serde(rename = "date_format")]
    pub date_format: Option<crate::datadogV1_20270101::model::TimeseriesXAxisDateFormat>,
    /// Label.
    #[serde(rename = "label")]
    pub label: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimeseriesXAxis {
    pub fn new() -> TimeseriesXAxis {
        TimeseriesXAxis {
            date_format: None,
            label: None,
            _unparsed: false,
        }
    }

    pub fn date_format(
        mut self,
        value: crate::datadogV1_20270101::model::TimeseriesXAxisDateFormat,
    ) -> Self {
        self.date_format = Some(value);
        self
    }

    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
        self
    }
}

impl Default for TimeseriesXAxis {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for TimeseriesXAxis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimeseriesXAxisVisitor;
        impl<'a> Visitor<'a> for TimeseriesXAxisVisitor {
            type Value = TimeseriesXAxis;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut date_format: Option<
                    crate::datadogV1_20270101::model::TimeseriesXAxisDateFormat,
                > = None;
                let mut label: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "date_format" => {
                            if v.is_null() {
                                continue;
                            }
                            date_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "label" => {
                            if v.is_null() {
                                continue;
                            }
                            label = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = TimeseriesXAxis {
                    date_format,
                    label,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimeseriesXAxisVisitor)
    }
}
