// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Heatgrid Discrete Config Discrete.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatgridDiscreteConfigDiscrete {
    /// Bins.
    #[serde(rename = "bins")]
    pub bins: Vec<crate::datadogV1_20270101::model::HeatgridBin>,
    /// Discrete color mode discriminator for heatgrids.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV1_20270101::model::HeatgridDiscreteMode,
    /// Custom color source discriminator for heatgrids.
    #[serde(rename = "source")]
    pub source: crate::datadogV1_20270101::model::HeatgridColorSourceCustom,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HeatgridDiscreteConfigDiscrete {
    pub fn new(
        bins: Vec<crate::datadogV1_20270101::model::HeatgridBin>,
        mode: crate::datadogV1_20270101::model::HeatgridDiscreteMode,
        source: crate::datadogV1_20270101::model::HeatgridColorSourceCustom,
    ) -> HeatgridDiscreteConfigDiscrete {
        HeatgridDiscreteConfigDiscrete {
            bins,
            mode,
            source,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for HeatgridDiscreteConfigDiscrete {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HeatgridDiscreteConfigDiscreteVisitor;
        impl<'a> Visitor<'a> for HeatgridDiscreteConfigDiscreteVisitor {
            type Value = HeatgridDiscreteConfigDiscrete;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut bins: Option<Vec<crate::datadogV1_20270101::model::HeatgridBin>> = None;
                let mut mode: Option<crate::datadogV1_20270101::model::HeatgridDiscreteMode> = None;
                let mut source: Option<
                    crate::datadogV1_20270101::model::HeatgridColorSourceCustom,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "bins" => {
                            bins = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mode" => {
                            mode = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _mode) = mode {
                                match _mode {
                                    crate::datadogV1_20270101::model::HeatgridDiscreteMode::UnparsedObject(_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV1_20270101::model::HeatgridColorSourceCustom::UnparsedObject(_source) => {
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
                let bins = bins.ok_or_else(|| M::Error::missing_field("bins"))?;
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;

                let content = HeatgridDiscreteConfigDiscrete {
                    bins,
                    mode,
                    source,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HeatgridDiscreteConfigDiscreteVisitor)
    }
}
