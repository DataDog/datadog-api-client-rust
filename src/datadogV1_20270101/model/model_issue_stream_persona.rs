// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssueStreamPersona {
    ALL,
    BROWSER,
    MOBILE,
    BACKEND,
    AGENT,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for IssueStreamPersona {
    fn to_string(&self) -> String {
        match self {
            Self::ALL => String::from("all"),
            Self::BROWSER => String::from("browser"),
            Self::MOBILE => String::from("mobile"),
            Self::BACKEND => String::from("backend"),
            Self::AGENT => String::from("agent"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for IssueStreamPersona {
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

impl<'de> Deserialize<'de> for IssueStreamPersona {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "all" => Self::ALL,
            "browser" => Self::BROWSER,
            "mobile" => Self::MOBILE,
            "backend" => Self::BACKEND,
            "agent" => Self::AGENT,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
