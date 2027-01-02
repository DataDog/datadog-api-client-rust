// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RangePalette {
    TRANSPARENT_TO_GREEN,
    TRANSPARENT_TO_ORANGE,
    TRANSPARENT_TO_RED,
    TRANSPARENT_TO_BLUE,
    RED_TRANSPARENT_GREEN,
    RED_TRANSPARENT_BLUE,
    VIVID_TRANSPARENT_TO_GREEN,
    VIVID_TRANSPARENT_TO_ORANGE,
    VIVID_TRANSPARENT_TO_RED,
    VIVID_TRANSPARENT_TO_BLUE,
    VIVID_RED_TRANSPARENT_GREEN,
    VIVID_RED_TRANSPARENT_BLUE,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for RangePalette {
    fn to_string(&self) -> String {
        match self {
            Self::TRANSPARENT_TO_GREEN => String::from("transparent_to_green"),
            Self::TRANSPARENT_TO_ORANGE => String::from("transparent_to_orange"),
            Self::TRANSPARENT_TO_RED => String::from("transparent_to_red"),
            Self::TRANSPARENT_TO_BLUE => String::from("transparent_to_blue"),
            Self::RED_TRANSPARENT_GREEN => String::from("red_transparent_green"),
            Self::RED_TRANSPARENT_BLUE => String::from("red_transparent_blue"),
            Self::VIVID_TRANSPARENT_TO_GREEN => String::from("vivid_transparent_to_green"),
            Self::VIVID_TRANSPARENT_TO_ORANGE => String::from("vivid_transparent_to_orange"),
            Self::VIVID_TRANSPARENT_TO_RED => String::from("vivid_transparent_to_red"),
            Self::VIVID_TRANSPARENT_TO_BLUE => String::from("vivid_transparent_to_blue"),
            Self::VIVID_RED_TRANSPARENT_GREEN => String::from("vivid_red_transparent_green"),
            Self::VIVID_RED_TRANSPARENT_BLUE => String::from("vivid_red_transparent_blue"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for RangePalette {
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

impl<'de> Deserialize<'de> for RangePalette {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "transparent_to_green" => Self::TRANSPARENT_TO_GREEN,
            "transparent_to_orange" => Self::TRANSPARENT_TO_ORANGE,
            "transparent_to_red" => Self::TRANSPARENT_TO_RED,
            "transparent_to_blue" => Self::TRANSPARENT_TO_BLUE,
            "red_transparent_green" => Self::RED_TRANSPARENT_GREEN,
            "red_transparent_blue" => Self::RED_TRANSPARENT_BLUE,
            "vivid_transparent_to_green" => Self::VIVID_TRANSPARENT_TO_GREEN,
            "vivid_transparent_to_orange" => Self::VIVID_TRANSPARENT_TO_ORANGE,
            "vivid_transparent_to_red" => Self::VIVID_TRANSPARENT_TO_RED,
            "vivid_transparent_to_blue" => Self::VIVID_TRANSPARENT_TO_BLUE,
            "vivid_red_transparent_green" => Self::VIVID_RED_TRANSPARENT_GREEN,
            "vivid_red_transparent_blue" => Self::VIVID_RED_TRANSPARENT_BLUE,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
