// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IndexedListStreamDataSource {
    ERRORS_STREAM,
    RECOMMENDATIONS_STREAM,
    SECURITY_RUNTIME_STREAM,
    DATABASE_RECOMMENDATIONS_STREAM,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for IndexedListStreamDataSource {
    fn to_string(&self) -> String {
        match self {
            Self::ERRORS_STREAM => String::from("errors_stream"),
            Self::RECOMMENDATIONS_STREAM => String::from("recommendations_stream"),
            Self::SECURITY_RUNTIME_STREAM => String::from("security_runtime_stream"),
            Self::DATABASE_RECOMMENDATIONS_STREAM => {
                String::from("database_recommendations_stream")
            }
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for IndexedListStreamDataSource {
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

impl<'de> Deserialize<'de> for IndexedListStreamDataSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "errors_stream" => Self::ERRORS_STREAM,
            "recommendations_stream" => Self::RECOMMENDATIONS_STREAM,
            "security_runtime_stream" => Self::SECURITY_RUNTIME_STREAM,
            "database_recommendations_stream" => Self::DATABASE_RECOMMENDATIONS_STREAM,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
