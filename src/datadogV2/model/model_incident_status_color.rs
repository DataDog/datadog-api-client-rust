// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IncidentStatusColor {
    RED,
    AMBER,
    ORANGE,
    YELLOW,
    GREEN,
    PURPLE,
    GREY,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for IncidentStatusColor {
    fn to_string(&self) -> String {
        match self {
            Self::RED => String::from("red"),
            Self::AMBER => String::from("amber"),
            Self::ORANGE => String::from("orange"),
            Self::YELLOW => String::from("yellow"),
            Self::GREEN => String::from("green"),
            Self::PURPLE => String::from("purple"),
            Self::GREY => String::from("grey"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for IncidentStatusColor {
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

impl<'de> Deserialize<'de> for IncidentStatusColor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "red" => Self::RED,
            "amber" => Self::AMBER,
            "orange" => Self::ORANGE,
            "yellow" => Self::YELLOW,
            "green" => Self::GREEN,
            "purple" => Self::PURPLE,
            "grey" => Self::GREY,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
