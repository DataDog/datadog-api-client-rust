// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CustomTopologyMapLayoutDirection {
    TOP_TO_BOTTOM,
    BOTTOM_TO_TOP,
    LEFT_TO_RIGHT,
    RIGHT_TO_LEFT,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for CustomTopologyMapLayoutDirection {
    fn to_string(&self) -> String {
        match self {
            Self::TOP_TO_BOTTOM => String::from("top-to-bottom"),
            Self::BOTTOM_TO_TOP => String::from("bottom-to-top"),
            Self::LEFT_TO_RIGHT => String::from("left-to-right"),
            Self::RIGHT_TO_LEFT => String::from("right-to-left"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for CustomTopologyMapLayoutDirection {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::UnparsedObject(v) => v.serialize(serializer),
            _ => serializer.serialize_str(self.to_string().as_str()),
        }
    }
}

impl<'de> Deserialize<'de> for CustomTopologyMapLayoutDirection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "top-to-bottom" => Self::TOP_TO_BOTTOM,
            "bottom-to-top" => Self::BOTTOM_TO_TOP,
            "left-to-right" => Self::LEFT_TO_RIGHT,
            "right-to-left" => Self::RIGHT_TO_LEFT,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
