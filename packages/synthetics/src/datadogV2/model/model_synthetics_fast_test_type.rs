// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SyntheticsFastTestType {
    FAST_API,
    FAST_BROWSER,
    API,
    NETWORK,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SyntheticsFastTestType {
    fn to_string(&self) -> String {
        match self {
            Self::FAST_API => String::from("fast-api"),
            Self::FAST_BROWSER => String::from("fast-browser"),
            Self::API => String::from("api"),
            Self::NETWORK => String::from("network"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SyntheticsFastTestType {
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

impl<'de> Deserialize<'de> for SyntheticsFastTestType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "fast-api" => Self::FAST_API,
            "fast-browser" => Self::FAST_BROWSER,
            "api" => Self::API,
            "network" => Self::NETWORK,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
