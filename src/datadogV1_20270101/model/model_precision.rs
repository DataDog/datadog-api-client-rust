// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The precision to round to. '*' denotes maximum precision (10).
/// In the Query Table, 'integer' means integers are formatted as strings.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Precision {
    F64(f64),
    PrecisionEnum(Box<crate::datadogV1_20270101::model::PrecisionEnum>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for Precision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<f64>(value.clone()) {
            return Ok(Precision::F64(_v));
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV1_20270101::model::PrecisionEnum>>(
            value.clone(),
        ) {
            match *_v {
                crate::datadogV1_20270101::model::PrecisionEnum::UnparsedObject(_v) => {}
                _ => return Ok(Precision::PrecisionEnum(_v)),
            }
        }

        return Ok(Precision::UnparsedObject(crate::datadog::UnparsedObject {
            value,
        }));
    }
}
