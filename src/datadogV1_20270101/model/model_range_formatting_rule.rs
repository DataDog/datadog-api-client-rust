// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A rule that formats values according to where they fall on a range or scale
///
/// For example, can be used to implement a color scale whose shade is based on the data value's position along the scale
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RangeFormattingRule {
    /// Max.
    #[serde(rename = "max")]
    pub max: Option<f64>,
    /// Min.
    #[serde(rename = "min")]
    pub min: Option<f64>,
    /// Range Palette.
    #[serde(rename = "palette")]
    pub palette: crate::datadogV1_20270101::model::RangePalette,
    /// Whether to reverse the color palette scale, making high values get mapped to the low end of the scale
    #[serde(rename = "reverse")]
    pub reverse: Option<bool>,
    /// Scale Type.
    #[serde(rename = "scale")]
    pub scale: Option<crate::datadogV1_20270101::model::ScaleType>,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::RangeFormattingRuleType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RangeFormattingRule {
    pub fn new(
        palette: crate::datadogV1_20270101::model::RangePalette,
        type_: crate::datadogV1_20270101::model::RangeFormattingRuleType,
    ) -> RangeFormattingRule {
        RangeFormattingRule {
            max: None,
            min: None,
            palette,
            reverse: None,
            scale: None,
            type_,
            _unparsed: false,
        }
    }

    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    pub fn reverse(mut self, value: bool) -> Self {
        self.reverse = Some(value);
        self
    }

    pub fn scale(mut self, value: crate::datadogV1_20270101::model::ScaleType) -> Self {
        self.scale = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for RangeFormattingRule {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RangeFormattingRuleVisitor;
        impl<'a> Visitor<'a> for RangeFormattingRuleVisitor {
            type Value = RangeFormattingRule;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut max: Option<f64> = None;
                let mut min: Option<f64> = None;
                let mut palette: Option<crate::datadogV1_20270101::model::RangePalette> = None;
                let mut reverse: Option<bool> = None;
                let mut scale: Option<crate::datadogV1_20270101::model::ScaleType> = None;
                let mut type_: Option<crate::datadogV1_20270101::model::RangeFormattingRuleType> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "max" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            max = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            min = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "palette" => {
                            palette = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _palette) = palette {
                                match _palette {
                                    crate::datadogV1_20270101::model::RangePalette::UnparsedObject(_palette) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "reverse" => {
                            if v.is_null() {
                                continue;
                            }
                            reverse = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::RangeFormattingRuleType::UnparsedObject(_type_) => {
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
                let palette = palette.ok_or_else(|| M::Error::missing_field("palette"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = RangeFormattingRule {
                    max,
                    min,
                    palette,
                    reverse,
                    scale,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RangeFormattingRuleVisitor)
    }
}
