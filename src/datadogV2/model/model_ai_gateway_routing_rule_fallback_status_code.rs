// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AiGatewayRoutingRuleFallbackStatusCode {
    BAD_REQUEST,
    NOT_FOUND,
    CONFLICT,
    PAYLOAD_TOO_LARGE,
    UNPROCESSABLE_ENTITY,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl Serialize for AiGatewayRoutingRuleFallbackStatusCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::UnparsedObject(v) => v.serialize(serializer),
            Self::BAD_REQUEST => serializer.serialize_i32(400),
            Self::NOT_FOUND => serializer.serialize_i32(404),
            Self::CONFLICT => serializer.serialize_i32(409),
            Self::PAYLOAD_TOO_LARGE => serializer.serialize_i32(413),
            Self::UNPROCESSABLE_ENTITY => serializer.serialize_i32(422),
        }
    }
}

impl<'de> Deserialize<'de> for AiGatewayRoutingRuleFallbackStatusCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: i32 = i32::deserialize(deserializer)?;
        Ok(match s {
            400 => Self::BAD_REQUEST,
            404 => Self::NOT_FOUND,
            409 => Self::CONFLICT,
            413 => Self::PAYLOAD_TOO_LARGE,
            422 => Self::UNPROCESSABLE_ENTITY,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::Number(s.into()),
            }),
        })
    }
}
