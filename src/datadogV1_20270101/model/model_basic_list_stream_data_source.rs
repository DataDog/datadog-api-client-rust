// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BasicListStreamDataSource {
    CASE_STREAM,
    WATCHDOG_ALERTS,
    INCIDENTS_STREAM,
    DETECTION_RULES,
    DATA_OBSERVABILITY_ASSETS,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for BasicListStreamDataSource {
    fn to_string(&self) -> String {
        match self {
            Self::CASE_STREAM => String::from("case_stream"),
            Self::WATCHDOG_ALERTS => String::from("watchdog_alerts"),
            Self::INCIDENTS_STREAM => String::from("incidents_stream"),
            Self::DETECTION_RULES => String::from("detection_rules"),
            Self::DATA_OBSERVABILITY_ASSETS => String::from("data_observability_assets"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for BasicListStreamDataSource {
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

impl<'de> Deserialize<'de> for BasicListStreamDataSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "case_stream" => Self::CASE_STREAM,
            "watchdog_alerts" => Self::WATCHDOG_ALERTS,
            "incidents_stream" => Self::INCIDENTS_STREAM,
            "detection_rules" => Self::DETECTION_RULES,
            "data_observability_assets" => Self::DATA_OBSERVABILITY_ASSETS,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
