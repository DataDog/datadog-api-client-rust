// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutcomeState {
    PASS,
    FAIL,
    SKIP,
    NOT_APPLICABLE,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for OutcomeState {
    fn to_string(&self) -> String {
        match self {
            Self::PASS => String::from("pass"),
            Self::FAIL => String::from("fail"),
            Self::SKIP => String::from("skip"),
            Self::NOT_APPLICABLE => String::from("n/a"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for OutcomeState {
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

impl<'de> Deserialize<'de> for OutcomeState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "pass" => Self::PASS,
            "fail" => Self::FAIL,
            "skip" => Self::SKIP,
            "n/a" => Self::NOT_APPLICABLE,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
