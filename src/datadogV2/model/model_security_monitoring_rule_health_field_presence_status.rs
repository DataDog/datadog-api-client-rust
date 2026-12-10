// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityMonitoringRuleHealthFieldPresenceStatus {
    MONITORING,
    DRIFTING,
    TRAILING_SILENCE,
    NO_MATCHES,
    UNSUPPORTED,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityMonitoringRuleHealthFieldPresenceStatus {
    fn to_string(&self) -> String {
        match self {
            Self::MONITORING => String::from("MONITORING"),
            Self::DRIFTING => String::from("DRIFTING"),
            Self::TRAILING_SILENCE => String::from("TRAILING_SILENCE"),
            Self::NO_MATCHES => String::from("NO_MATCHES"),
            Self::UNSUPPORTED => String::from("UNSUPPORTED"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityMonitoringRuleHealthFieldPresenceStatus {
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthFieldPresenceStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "MONITORING" => Self::MONITORING,
            "DRIFTING" => Self::DRIFTING,
            "TRAILING_SILENCE" => Self::TRAILING_SILENCE,
            "NO_MATCHES" => Self::NO_MATCHES,
            "UNSUPPORTED" => Self::UNSUPPORTED,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
