// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Axis configuration for the x-axis of a distribution widget
/// Since a distribution widget x-axis shows a scale of values, the options are slightly different than normal y-axes
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistributionXAxis {
    /// Include zero on the axis.
    #[serde(rename = "include_zero")]
    pub include_zero: Option<bool>,
    /// Axis bound value: a numeric bound, numeric string, or "auto".
    #[serde(rename = "max")]
    pub max: Option<crate::datadogV1_20270101::model::AxisBound>,
    /// Axis bound value: a numeric bound, numeric string, or "auto".
    #[serde(rename = "min")]
    pub min: Option<crate::datadogV1_20270101::model::AxisBound>,
    /// Number of value buckets to target, aka the resolution of the value bins
    #[serde(rename = "num_buckets")]
    pub num_buckets: Option<f64>,
    /// Distribution Scale Type.
    #[serde(rename = "scale")]
    pub scale: Option<crate::datadogV1_20270101::model::DistributionScaleType>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DistributionXAxis {
    pub fn new() -> DistributionXAxis {
        DistributionXAxis {
            include_zero: None,
            max: None,
            min: None,
            num_buckets: None,
            scale: None,
            _unparsed: false,
        }
    }

    pub fn include_zero(mut self, value: bool) -> Self {
        self.include_zero = Some(value);
        self
    }

    pub fn max(mut self, value: crate::datadogV1_20270101::model::AxisBound) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: crate::datadogV1_20270101::model::AxisBound) -> Self {
        self.min = Some(value);
        self
    }

    pub fn num_buckets(mut self, value: f64) -> Self {
        self.num_buckets = Some(value);
        self
    }

    pub fn scale(mut self, value: crate::datadogV1_20270101::model::DistributionScaleType) -> Self {
        self.scale = Some(value);
        self
    }
}

impl Default for DistributionXAxis {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for DistributionXAxis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DistributionXAxisVisitor;
        impl<'a> Visitor<'a> for DistributionXAxisVisitor {
            type Value = DistributionXAxis;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut include_zero: Option<bool> = None;
                let mut max: Option<crate::datadogV1_20270101::model::AxisBound> = None;
                let mut min: Option<crate::datadogV1_20270101::model::AxisBound> = None;
                let mut num_buckets: Option<f64> = None;
                let mut scale: Option<crate::datadogV1_20270101::model::DistributionScaleType> =
                    None;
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
                        "max" => {
                            if v.is_null() {
                                continue;
                            }
                            max = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _max) = max {
                                match _max {
                                    crate::datadogV1_20270101::model::AxisBound::UnparsedObject(
                                        _max,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "min" => {
                            if v.is_null() {
                                continue;
                            }
                            min = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _min) = min {
                                match _min {
                                    crate::datadogV1_20270101::model::AxisBound::UnparsedObject(
                                        _min,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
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
                                    crate::datadogV1_20270101::model::DistributionScaleType::UnparsedObject(_scale) => {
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

                let content = DistributionXAxis {
                    include_zero,
                    max,
                    min,
                    num_buckets,
                    scale,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DistributionXAxisVisitor)
    }
}
