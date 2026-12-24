// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssueStreamDataSource {
    APM_ISSUE_STREAM,
    RUM_ISSUE_STREAM,
    LOGS_ISSUE_STREAM,
    ISSUE_STREAM,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for IssueStreamDataSource {
    fn to_string(&self) -> String {
        match self {
            Self::APM_ISSUE_STREAM => String::from("apm_issue_stream"),
            Self::RUM_ISSUE_STREAM => String::from("rum_issue_stream"),
            Self::LOGS_ISSUE_STREAM => String::from("logs_issue_stream"),
            Self::ISSUE_STREAM => String::from("issue_stream"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for IssueStreamDataSource {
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

impl<'de> Deserialize<'de> for IssueStreamDataSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "apm_issue_stream" => Self::APM_ISSUE_STREAM,
            "rum_issue_stream" => Self::RUM_ISSUE_STREAM,
            "logs_issue_stream" => Self::LOGS_ISSUE_STREAM,
            "issue_stream" => Self::ISSUE_STREAM,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
