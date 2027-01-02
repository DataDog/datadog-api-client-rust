// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MonitorSummaryWidgetDefinitionLastTriggeredFormat {
    BOTH,
    RELATIVE,
    ABSOLUTE,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MonitorSummaryWidgetDefinitionLastTriggeredFormat {
    fn to_string(&self) -> String {
        match self {
            Self::BOTH => String::from("both"),
            Self::RELATIVE => String::from("relative"),
            Self::ABSOLUTE => String::from("absolute"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MonitorSummaryWidgetDefinitionLastTriggeredFormat {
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

impl<'de> Deserialize<'de> for MonitorSummaryWidgetDefinitionLastTriggeredFormat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "both" => Self::BOTH,
            "relative" => Self::RELATIVE,
            "absolute" => Self::ABSOLUTE,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
