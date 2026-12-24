// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Y-axis controls for the widget.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatMapWidgetDefinitionYaxis {
    /// Include zero on the axis.
    #[serde(rename = "include_zero")]
    pub include_zero: Option<bool>,
    /// The label of the axis to display on the graph. Only usable on Scatterplot Widgets.
    #[serde(rename = "label")]
    pub label: Option<String>,
    /// Specifies maximum numeric value to show on the axis. Defaults to `auto`.
    #[serde(rename = "max")]
    pub max: Option<String>,
    /// Specifies minimum numeric value to show on the axis. Defaults to `auto`.
    #[serde(rename = "min")]
    pub min: Option<String>,
    /// Num buckets.
    #[serde(rename = "num_buckets")]
    pub num_buckets: Option<f64>,
    /// Scale Type.
    #[serde(rename = "scale")]
    pub scale: Option<crate::datadogV1_20270101::model::ScaleType>,
    /// Whether to display the unit.
    #[serde(rename = "show_unit")]
    pub show_unit: Option<bool>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HeatMapWidgetDefinitionYaxis {
    pub fn new() -> HeatMapWidgetDefinitionYaxis {
        HeatMapWidgetDefinitionYaxis {
            include_zero: None,
            label: None,
            max: None,
            min: None,
            num_buckets: None,
            scale: None,
            show_unit: None,
            _unparsed: false,
        }
    }

    pub fn include_zero(mut self, value: bool) -> Self {
        self.include_zero = Some(value);
        self
    }

    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
        self
    }

    pub fn max(mut self, value: String) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: String) -> Self {
        self.min = Some(value);
        self
    }

    pub fn num_buckets(mut self, value: f64) -> Self {
        self.num_buckets = Some(value);
        self
    }

    pub fn scale(mut self, value: crate::datadogV1_20270101::model::ScaleType) -> Self {
        self.scale = Some(value);
        self
    }

    pub fn show_unit(mut self, value: bool) -> Self {
        self.show_unit = Some(value);
        self
    }
}

impl Default for HeatMapWidgetDefinitionYaxis {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for HeatMapWidgetDefinitionYaxis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HeatMapWidgetDefinitionYaxisVisitor;
        impl<'a> Visitor<'a> for HeatMapWidgetDefinitionYaxisVisitor {
            type Value = HeatMapWidgetDefinitionYaxis;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut include_zero: Option<bool> = None;
                let mut label: Option<String> = None;
                let mut max: Option<String> = None;
                let mut min: Option<String> = None;
                let mut num_buckets: Option<f64> = None;
                let mut scale: Option<crate::datadogV1_20270101::model::ScaleType> = None;
                let mut show_unit: Option<bool> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "include_zero" => {
                            if v.is_null() {
                                continue;
                            }
                            include_zero =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "label" => {
                            if v.is_null() {
                                continue;
                            }
                            label = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max" => {
                            if v.is_null() {
                                continue;
                            }
                            max = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min" => {
                            if v.is_null() {
                                continue;
                            }
                            min = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "num_buckets" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            num_buckets =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scale" => {
                            if v.is_null() {
                                continue;
                            }
                            scale = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _scale) = scale {
                                match _scale {
                                    crate::datadogV1_20270101::model::ScaleType::UnparsedObject(
                                        _scale,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "show_unit" => {
                            if v.is_null() {
                                continue;
                            }
                            show_unit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = HeatMapWidgetDefinitionYaxis {
                    include_zero,
                    label,
                    max,
                    min,
                    num_buckets,
                    scale,
                    show_unit,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HeatMapWidgetDefinitionYaxisVisitor)
    }
}
