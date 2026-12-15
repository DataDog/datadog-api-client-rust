// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AutomationRuleActionIntegrationType {
    JIRA,
    SERVICENOW,
    LINEAR,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for AutomationRuleActionIntegrationType {
    fn to_string(&self) -> String {
        match self {
            Self::JIRA => String::from("JIRA"),
            Self::SERVICENOW => String::from("SERVICENOW"),
            Self::LINEAR => String::from("LINEAR"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for AutomationRuleActionIntegrationType {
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

impl<'de> Deserialize<'de> for AutomationRuleActionIntegrationType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "JIRA" => Self::JIRA,
            "SERVICENOW" => Self::SERVICENOW,
            "LINEAR" => Self::LINEAR,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
