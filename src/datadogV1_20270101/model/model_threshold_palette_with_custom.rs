// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Threshold Palette With Custom.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ThresholdPaletteWithCustom {
    ThresholdPalette(Box<crate::datadogV1_20270101::model::ThresholdPalette>),
    ThresholdPaletteWithCustomEnum(
        Box<crate::datadogV1_20270101::model::ThresholdPaletteWithCustomEnum>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ThresholdPaletteWithCustom {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ThresholdPalette>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::ThresholdPalette::UnparsedObject(_v) => {}
                _ => return Ok(ThresholdPaletteWithCustom::ThresholdPalette(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ThresholdPaletteWithCustomEnum>,
        >(value.clone())
        {
            match *_v {
				crate::datadogV1_20270101::model::ThresholdPaletteWithCustomEnum::UnparsedObject(_v) => {},
				_ => {
					return Ok(ThresholdPaletteWithCustom::ThresholdPaletteWithCustomEnum(_v))
				}
			}
        }

        return Ok(ThresholdPaletteWithCustom::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
