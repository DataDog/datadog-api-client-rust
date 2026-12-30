// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CampaignPriority {
    HIGH,
    MEDIUM,
    LOW,
    NO_PRIORITY,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for CampaignPriority {
    fn to_string(&self) -> String {
        match self {
            Self::HIGH => String::from("high"),
            Self::MEDIUM => String::from("medium"),
            Self::LOW => String::from("low"),
            Self::NO_PRIORITY => String::from("no_priority"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for CampaignPriority {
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

impl<'de> Deserialize<'de> for CampaignPriority {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "high" => Self::HIGH,
            "medium" => Self::MEDIUM,
            "low" => Self::LOW,
            "no_priority" => Self::NO_PRIORITY,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
