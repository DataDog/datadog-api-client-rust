// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The layout for a widget on a `free` or **new dashboard layout** dashboard.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WidgetLayout {
    /// The height of the widget.
    #[serde(rename = "height")]
    pub height: Option<f64>,
    /// Whether the widget should be the first one on the second column in high density or not.
    #[serde(rename = "is_column_break")]
    pub is_column_break: Option<bool>,
    /// Optional parent container layout identifier.
    #[serde(rename = "parent", default, with = "::serde_with::rust::double_option")]
    pub parent: Option<Option<f64>>,
    /// The width of the widget.
    #[serde(rename = "width")]
    pub width: Option<f64>,
    /// The position of the widget on the x (horizontal) axis.
    #[serde(rename = "x")]
    pub x: f64,
    /// The position of the widget on the y (vertical) axis.
    #[serde(rename = "y")]
    pub y: f64,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl WidgetLayout {
    pub fn new(x: f64, y: f64) -> WidgetLayout {
        WidgetLayout {
            height: None,
            is_column_break: None,
            parent: None,
            width: None,
            x,
            y,
            _unparsed: false,
        }
    }

    pub fn height(mut self, value: f64) -> Self {
        self.height = Some(value);
        self
    }

    pub fn is_column_break(mut self, value: bool) -> Self {
        self.is_column_break = Some(value);
        self
    }

    pub fn parent(mut self, value: Option<f64>) -> Self {
        self.parent = Some(value);
        self
    }

    pub fn width(mut self, value: f64) -> Self {
        self.width = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for WidgetLayout {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct WidgetLayoutVisitor;
        impl<'a> Visitor<'a> for WidgetLayoutVisitor {
            type Value = WidgetLayout;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut height: Option<f64> = None;
                let mut is_column_break: Option<bool> = None;
                let mut parent: Option<Option<f64>> = None;
                let mut width: Option<f64> = None;
                let mut x: Option<f64> = None;
                let mut y: Option<f64> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "height" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            height = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_column_break" => {
                            if v.is_null() {
                                continue;
                            }
                            is_column_break =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            parent = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "width" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            width = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "x" => {
                            x = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "y" => {
                            y = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let x = x.ok_or_else(|| M::Error::missing_field("x"))?;
                let y = y.ok_or_else(|| M::Error::missing_field("y"))?;

                let content = WidgetLayout {
                    height,
                    is_column_break,
                    parent,
                    width,
                    x,
                    y,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(WidgetLayoutVisitor)
    }
}
