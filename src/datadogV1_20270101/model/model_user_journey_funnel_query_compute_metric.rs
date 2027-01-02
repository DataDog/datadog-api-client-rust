// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UserJourneyFunnelQueryComputeMetric {
    USR_ID,
    SESSION_ID,
    DD_CONVERSION_RATE,
    DD_CONVERSION,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for UserJourneyFunnelQueryComputeMetric {
    fn to_string(&self) -> String {
        match self {
            Self::USR_ID => String::from("@usr.id"),
            Self::SESSION_ID => String::from("@session.id"),
            Self::DD_CONVERSION_RATE => String::from("__dd.conversion_rate"),
            Self::DD_CONVERSION => String::from("__dd.conversion"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for UserJourneyFunnelQueryComputeMetric {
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

impl<'de> Deserialize<'de> for UserJourneyFunnelQueryComputeMetric {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "@usr.id" => Self::USR_ID,
            "@session.id" => Self::SESSION_ID,
            "__dd.conversion_rate" => Self::DD_CONVERSION_RATE,
            "__dd.conversion" => Self::DD_CONVERSION,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
