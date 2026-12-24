// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Which kind of measurement to compute for the SLO over time.
/// Each of these is a different way of understanding the status of the SLO history
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SloMeasure {
    SloMeasureEnum(Box<crate::datadogV1_20270101::model::SloMeasureEnum>),
    SloMeasureEvents(Box<crate::datadogV1_20270101::model::SloMeasureEvents>),
    SloMeasureMinutes(Box<crate::datadogV1_20270101::model::SloMeasureMinutes>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for SloMeasure {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SloMeasureEnum>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::SloMeasureEnum::UnparsedObject(_v) => {}
                _ => return Ok(SloMeasure::SloMeasureEnum(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SloMeasureEvents>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::SloMeasureEvents::UnparsedObject(_v) => {}
                _ => return Ok(SloMeasure::SloMeasureEvents(_v)),
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::SloMeasureMinutes>,
        >(value.clone())
        {
            match *_v {
                crate::datadogV1_20270101::model::SloMeasureMinutes::UnparsedObject(_v) => {}
                _ => return Ok(SloMeasure::SloMeasureMinutes(_v)),
            }
        }

        return Ok(SloMeasure::UnparsedObject(crate::datadog::UnparsedObject {
            value,
        }));
    }
}
