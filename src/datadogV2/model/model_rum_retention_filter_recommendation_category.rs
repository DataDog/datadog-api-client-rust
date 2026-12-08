// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RUMRetentionFilterRecommendationCategory {
    DYNAMIC_SESSION_SAMPLING,
    ERRORS,
    SLOW_PERFORMANCE,
    USER_ACTIVITY,
    ADDED_ON_PRODUCTS,
    SPECIFIC_VERSIONS,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for RUMRetentionFilterRecommendationCategory {
    fn to_string(&self) -> String {
        match self {
            Self::DYNAMIC_SESSION_SAMPLING => String::from("dynamic-session-sampling"),
            Self::ERRORS => String::from("errors"),
            Self::SLOW_PERFORMANCE => String::from("slow-performance"),
            Self::USER_ACTIVITY => String::from("user-activity"),
            Self::ADDED_ON_PRODUCTS => String::from("added-on-products"),
            Self::SPECIFIC_VERSIONS => String::from("specific-versions"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for RUMRetentionFilterRecommendationCategory {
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

impl<'de> Deserialize<'de> for RUMRetentionFilterRecommendationCategory {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "dynamic-session-sampling" => Self::DYNAMIC_SESSION_SAMPLING,
            "errors" => Self::ERRORS,
            "slow-performance" => Self::SLOW_PERFORMANCE,
            "user-activity" => Self::USER_ACTIVITY,
            "added-on-products" => Self::ADDED_ON_PRODUCTS,
            "specific-versions" => Self::SPECIFIC_VERSIONS,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
