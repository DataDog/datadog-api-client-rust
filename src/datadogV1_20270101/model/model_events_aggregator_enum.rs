// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventsAggregatorEnum {
    MIN,
    AVG,
    SUM,
    MAX,
    MEDIAN,
    DELTA,
    LATEST,
    CARDINALITY,
    EARLIEST,
    MOST_FREQUENT,
    COUNT,
    ANY,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for EventsAggregatorEnum {
    fn to_string(&self) -> String {
        match self {
            Self::MIN => String::from("min"),
            Self::AVG => String::from("avg"),
            Self::SUM => String::from("sum"),
            Self::MAX => String::from("max"),
            Self::MEDIAN => String::from("median"),
            Self::DELTA => String::from("delta"),
            Self::LATEST => String::from("latest"),
            Self::CARDINALITY => String::from("cardinality"),
            Self::EARLIEST => String::from("earliest"),
            Self::MOST_FREQUENT => String::from("most_frequent"),
            Self::COUNT => String::from("count"),
            Self::ANY => String::from("any"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for EventsAggregatorEnum {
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

impl<'de> Deserialize<'de> for EventsAggregatorEnum {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "min" => Self::MIN,
            "avg" => Self::AVG,
            "sum" => Self::SUM,
            "max" => Self::MAX,
            "median" => Self::MEDIAN,
            "delta" => Self::DELTA,
            "latest" => Self::LATEST,
            "cardinality" => Self::CARDINALITY,
            "earliest" => Self::EARLIEST,
            "most_frequent" => Self::MOST_FREQUENT,
            "count" => Self::COUNT,
            "any" => Self::ANY,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
