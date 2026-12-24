// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Specifies the duration of the comparison period used to retrieve past data.
/// This defines how far back in time the comparison should look.
///
/// If the `type` is set to `'custom_timeframe'`, then the `custom_timeframe` field
/// must also be provided to define the specific comparison range.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ChangeDuration {
    ChangeDurationCustomTimeframe(
        Box<crate::datadogV1_20270101::model::ChangeDurationCustomTimeframe>,
    ),
    ChangeDurationType(Box<crate::datadogV1_20270101::model::ChangeDurationType>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ChangeDuration {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeDurationCustomTimeframe>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ChangeDuration::ChangeDurationCustomTimeframe(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeDurationType>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ChangeDuration::ChangeDurationType(_v));
            }
        }

        return Ok(ChangeDuration::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
