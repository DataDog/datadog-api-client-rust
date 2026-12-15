// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ErrorTrackingIngestionSource {
    APM,
    LOGS,
    RUM,
    LLMOBS,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for ErrorTrackingIngestionSource {
    fn to_string(&self) -> String {
        match self {
            Self::APM => String::from("apm"),
            Self::LOGS => String::from("logs"),
            Self::RUM => String::from("rum"),
            Self::LLMOBS => String::from("llmobs"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for ErrorTrackingIngestionSource {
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

impl<'de> Deserialize<'de> for ErrorTrackingIngestionSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "apm" => Self::APM,
            "logs" => Self::LOGS,
            "rum" => Self::RUM,
            "llmobs" => Self::LLMOBS,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
