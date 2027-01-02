// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Heatgrid Gradient Config Gradient2.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatgridGradientConfigGradient2 {
    /// Gradient color mode discriminator for heatgrids.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV1_20270101::model::HeatgridGradientMode,
    /// Heatgrid Preset Name.
    #[serde(rename = "preset_name")]
    pub preset_name: crate::datadogV1_20270101::model::HeatgridPresetName,
    /// Preset color source discriminator for heatgrids.
    #[serde(rename = "source")]
    pub source: crate::datadogV1_20270101::model::HeatgridColorSourcePreset,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HeatgridGradientConfigGradient2 {
    pub fn new(
        mode: crate::datadogV1_20270101::model::HeatgridGradientMode,
        preset_name: crate::datadogV1_20270101::model::HeatgridPresetName,
        source: crate::datadogV1_20270101::model::HeatgridColorSourcePreset,
    ) -> HeatgridGradientConfigGradient2 {
        HeatgridGradientConfigGradient2 {
            mode,
            preset_name,
            source,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for HeatgridGradientConfigGradient2 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HeatgridGradientConfigGradient2Visitor;
        impl<'a> Visitor<'a> for HeatgridGradientConfigGradient2Visitor {
            type Value = HeatgridGradientConfigGradient2;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut mode: Option<crate::datadogV1_20270101::model::HeatgridGradientMode> = None;
                let mut preset_name: Option<crate::datadogV1_20270101::model::HeatgridPresetName> =
                    None;
                let mut source: Option<
                    crate::datadogV1_20270101::model::HeatgridColorSourcePreset,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "mode" => {
                            mode = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _mode) = mode {
                                match _mode {
                                    crate::datadogV1_20270101::model::HeatgridGradientMode::UnparsedObject(_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "preset_name" => {
                            preset_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _preset_name) = preset_name {
                                match _preset_name {
                                    crate::datadogV1_20270101::model::HeatgridPresetName::UnparsedObject(_preset_name) => {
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
                                    crate::datadogV1_20270101::model::HeatgridColorSourcePreset::UnparsedObject(_source) => {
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
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;
                let preset_name =
                    preset_name.ok_or_else(|| M::Error::missing_field("preset_name"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;

                let content = HeatgridGradientConfigGradient2 {
                    mode,
                    preset_name,
                    source,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HeatgridGradientConfigGradient2Visitor)
    }
}
