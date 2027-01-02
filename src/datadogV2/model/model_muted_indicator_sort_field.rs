// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MutedIndicatorSortField {
    INDICATOR,
    INDICATOR_TYPE,
    SOURCE,
    REASON,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MutedIndicatorSortField {
    fn to_string(&self) -> String {
        match self {
            Self::INDICATOR => String::from("indicator"),
            Self::INDICATOR_TYPE => String::from("indicator_type"),
            Self::SOURCE => String::from("source"),
            Self::REASON => String::from("reason"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MutedIndicatorSortField {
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

impl<'de> Deserialize<'de> for MutedIndicatorSortField {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "indicator" => Self::INDICATOR,
            "indicator_type" => Self::INDICATOR_TYPE,
            "source" => Self::SOURCE,
            "reason" => Self::REASON,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
