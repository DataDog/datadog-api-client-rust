// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssetType {
    REPOSITORY,
    SERVICE,
    HOST,
    HOSTIMAGE,
    IMAGE,
    SERVERLESSFUNCTION,
    SERVERLESSFUNCTIONCODE,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for AssetType {
    fn to_string(&self) -> String {
        match self {
            Self::REPOSITORY => String::from("Repository"),
            Self::SERVICE => String::from("Service"),
            Self::HOST => String::from("Host"),
            Self::HOSTIMAGE => String::from("HostImage"),
            Self::IMAGE => String::from("Image"),
            Self::SERVERLESSFUNCTION => String::from("ServerlessFunction"),
            Self::SERVERLESSFUNCTIONCODE => String::from("ServerlessFunctionCode"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for AssetType {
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

impl<'de> Deserialize<'de> for AssetType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "Repository" => Self::REPOSITORY,
            "Service" => Self::SERVICE,
            "Host" => Self::HOST,
            "HostImage" => Self::HOSTIMAGE,
            "Image" => Self::IMAGE,
            "ServerlessFunction" => Self::SERVERLESSFUNCTION,
            "ServerlessFunctionCode" => Self::SERVERLESSFUNCTIONCODE,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
