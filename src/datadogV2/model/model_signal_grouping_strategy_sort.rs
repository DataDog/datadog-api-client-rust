// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SignalGroupingStrategySort {
    NAME_ASCENDING,
    NAME_DESCENDING,
    UPDATED_AT_ASCENDING,
    UPDATED_AT_DESCENDING,
    CREATED_AT_ASCENDING,
    CREATED_AT_DESCENDING,
    STRATEGY_TYPE_ASCENDING,
    STRATEGY_TYPE_DESCENDING,
    LOOKBACK_ASCENDING,
    LOOKBACK_DESCENDING,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SignalGroupingStrategySort {
    fn to_string(&self) -> String {
        match self {
            Self::NAME_ASCENDING => String::from("name"),
            Self::NAME_DESCENDING => String::from("-name"),
            Self::UPDATED_AT_ASCENDING => String::from("updated_at"),
            Self::UPDATED_AT_DESCENDING => String::from("-updated_at"),
            Self::CREATED_AT_ASCENDING => String::from("created_at"),
            Self::CREATED_AT_DESCENDING => String::from("-created_at"),
            Self::STRATEGY_TYPE_ASCENDING => String::from("strategy_type"),
            Self::STRATEGY_TYPE_DESCENDING => String::from("-strategy_type"),
            Self::LOOKBACK_ASCENDING => String::from("lookback"),
            Self::LOOKBACK_DESCENDING => String::from("-lookback"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SignalGroupingStrategySort {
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

impl<'de> Deserialize<'de> for SignalGroupingStrategySort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "name" => Self::NAME_ASCENDING,
            "-name" => Self::NAME_DESCENDING,
            "updated_at" => Self::UPDATED_AT_ASCENDING,
            "-updated_at" => Self::UPDATED_AT_DESCENDING,
            "created_at" => Self::CREATED_AT_ASCENDING,
            "-created_at" => Self::CREATED_AT_DESCENDING,
            "strategy_type" => Self::STRATEGY_TYPE_ASCENDING,
            "-strategy_type" => Self::STRATEGY_TYPE_DESCENDING,
            "lookback" => Self::LOOKBACK_ASCENDING,
            "-lookback" => Self::LOOKBACK_DESCENDING,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
