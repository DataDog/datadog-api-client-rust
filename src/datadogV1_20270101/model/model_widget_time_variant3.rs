// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Widget Time Variant3.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WidgetTimeVariant3 {
    /// Hide incomplete cost data.
    #[serde(rename = "hide_incomplete_cost_data")]
    pub hide_incomplete_cost_data: Option<bool>,
    /// Offset.
    #[serde(rename = "offset")]
    pub offset: f64,
    /// Calendar-aligned time span type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::WidgetCalendarAlignedSpanType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl WidgetTimeVariant3 {
    pub fn new(
        offset: f64,
        type_: crate::datadogV1_20270101::model::WidgetCalendarAlignedSpanType,
    ) -> WidgetTimeVariant3 {
        WidgetTimeVariant3 {
            hide_incomplete_cost_data: None,
            offset,
            type_,
            _unparsed: false,
        }
    }

    pub fn hide_incomplete_cost_data(mut self, value: bool) -> Self {
        self.hide_incomplete_cost_data = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for WidgetTimeVariant3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct WidgetTimeVariant3Visitor;
        impl<'a> Visitor<'a> for WidgetTimeVariant3Visitor {
            type Value = WidgetTimeVariant3;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut hide_incomplete_cost_data: Option<bool> = None;
                let mut offset: Option<f64> = None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::WidgetCalendarAlignedSpanType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "hide_incomplete_cost_data" => {
                            if v.is_null() {
                                continue;
                            }
                            hide_incomplete_cost_data =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "offset" => {
                            offset = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::WidgetCalendarAlignedSpanType::UnparsedObject(_type_) => {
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
                let offset = offset.ok_or_else(|| M::Error::missing_field("offset"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = WidgetTimeVariant3 {
                    hide_incomplete_cost_data,
                    offset,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(WidgetTimeVariant3Visitor)
    }
}
