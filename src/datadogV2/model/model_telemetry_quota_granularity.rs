// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TelemetryQuotaGranularity {
    DAILY,
    MONTHLY,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for TelemetryQuotaGranularity {
    fn to_string(&self) -> String {
        match self {
            Self::DAILY => String::from("daily"),
            Self::MONTHLY => String::from("monthly"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for TelemetryQuotaGranularity {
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

impl<'de> Deserialize<'de> for TelemetryQuotaGranularity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "daily" => Self::DAILY,
            "monthly" => Self::MONTHLY,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
