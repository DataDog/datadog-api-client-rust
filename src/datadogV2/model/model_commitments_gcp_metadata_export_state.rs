// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommitmentsGcpMetadataExportState {
    MISSING,
    OPTED_OUT,
    PENDING,
    OK,
    ERROR,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for CommitmentsGcpMetadataExportState {
    fn to_string(&self) -> String {
        match self {
            Self::MISSING => String::from("missing"),
            Self::OPTED_OUT => String::from("opted_out"),
            Self::PENDING => String::from("pending"),
            Self::OK => String::from("ok"),
            Self::ERROR => String::from("error"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for CommitmentsGcpMetadataExportState {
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

impl<'de> Deserialize<'de> for CommitmentsGcpMetadataExportState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "missing" => Self::MISSING,
            "opted_out" => Self::OPTED_OUT,
            "pending" => Self::PENDING,
            "ok" => Self::OK,
            "error" => Self::ERROR,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
