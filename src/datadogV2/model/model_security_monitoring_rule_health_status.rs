// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityMonitoringRuleHealthStatus {
    UNSUPPORTED,
    MONITORING,
    NEEDS_ATTENTION,
    MUTED,
    ACK,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityMonitoringRuleHealthStatus {
    fn to_string(&self) -> String {
        match self {
            Self::UNSUPPORTED => String::from("UNSUPPORTED"),
            Self::MONITORING => String::from("MONITORING"),
            Self::NEEDS_ATTENTION => String::from("NEEDS_ATTENTION"),
            Self::MUTED => String::from("MUTED"),
            Self::ACK => String::from("ACK"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityMonitoringRuleHealthStatus {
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "UNSUPPORTED" => Self::UNSUPPORTED,
            "MONITORING" => Self::MONITORING,
            "NEEDS_ATTENTION" => Self::NEEDS_ATTENTION,
            "MUTED" => Self::MUTED,
            "ACK" => Self::ACK,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
