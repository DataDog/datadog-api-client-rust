// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityAgentSituationalKnowledgeSort {
    MODIFIED_AT_ASCENDING,
    MODIFIED_AT_DESCENDING,
    EXPIRATION_TIME_ASCENDING,
    EXPIRATION_TIME_DESCENDING,
    STATUS_ASCENDING,
    STATUS_DESCENDING,
    AUTHOR_UUID_ASCENDING,
    AUTHOR_UUID_DESCENDING,
    TITLE_ASCENDING,
    TITLE_DESCENDING,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityAgentSituationalKnowledgeSort {
    fn to_string(&self) -> String {
        match self {
            Self::MODIFIED_AT_ASCENDING => String::from("modified_at"),
            Self::MODIFIED_AT_DESCENDING => String::from("-modified_at"),
            Self::EXPIRATION_TIME_ASCENDING => String::from("expiration_time"),
            Self::EXPIRATION_TIME_DESCENDING => String::from("-expiration_time"),
            Self::STATUS_ASCENDING => String::from("status"),
            Self::STATUS_DESCENDING => String::from("-status"),
            Self::AUTHOR_UUID_ASCENDING => String::from("author_uuid"),
            Self::AUTHOR_UUID_DESCENDING => String::from("-author_uuid"),
            Self::TITLE_ASCENDING => String::from("title"),
            Self::TITLE_DESCENDING => String::from("-title"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityAgentSituationalKnowledgeSort {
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeSort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "modified_at" => Self::MODIFIED_AT_ASCENDING,
            "-modified_at" => Self::MODIFIED_AT_DESCENDING,
            "expiration_time" => Self::EXPIRATION_TIME_ASCENDING,
            "-expiration_time" => Self::EXPIRATION_TIME_DESCENDING,
            "status" => Self::STATUS_ASCENDING,
            "-status" => Self::STATUS_DESCENDING,
            "author_uuid" => Self::AUTHOR_UUID_ASCENDING,
            "-author_uuid" => Self::AUTHOR_UUID_DESCENDING,
            "title" => Self::TITLE_ASCENDING,
            "-title" => Self::TITLE_DESCENDING,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
