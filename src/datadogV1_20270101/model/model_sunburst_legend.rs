// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Sunburst Legend.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SunburstLegend {
    SunburstLegendAutomatic(Box<crate::datadogV1_20270101::model::SunburstLegendAutomatic>),
    SunburstKnownLegend(Box<crate::datadogV1_20270101::model::SunburstKnownLegend>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for SunburstLegend {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SunburstLegendAutomatic>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(SunburstLegend::SunburstLegendAutomatic(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SunburstKnownLegend>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::SunburstKnownLegend::UnparsedObject(_v) => {}
                _ => return Ok(SunburstLegend::SunburstKnownLegend(_v)),
            }
        }

        return Ok(SunburstLegend::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
