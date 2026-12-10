// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GpuBenchmarkRunStatus {
    QUEUED,
    APPLYING,
    RUNNING,
    COLLECTING,
    COMPLETED,
    CANCELLED,
    FAILED,
    INVALID,
    TIMEOUT,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for GpuBenchmarkRunStatus {
    fn to_string(&self) -> String {
        match self {
            Self::QUEUED => String::from("queued"),
            Self::APPLYING => String::from("applying"),
            Self::RUNNING => String::from("running"),
            Self::COLLECTING => String::from("collecting"),
            Self::COMPLETED => String::from("completed"),
            Self::CANCELLED => String::from("cancelled"),
            Self::FAILED => String::from("failed"),
            Self::INVALID => String::from("invalid"),
            Self::TIMEOUT => String::from("timeout"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for GpuBenchmarkRunStatus {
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

impl<'de> Deserialize<'de> for GpuBenchmarkRunStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "queued" => Self::QUEUED,
            "applying" => Self::APPLYING,
            "running" => Self::RUNNING,
            "collecting" => Self::COLLECTING,
            "completed" => Self::COMPLETED,
            "cancelled" => Self::CANCELLED,
            "failed" => Self::FAILED,
            "invalid" => Self::INVALID,
            "timeout" => Self::TIMEOUT,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
