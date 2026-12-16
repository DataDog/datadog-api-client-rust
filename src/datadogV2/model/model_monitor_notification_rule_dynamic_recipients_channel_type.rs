// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MonitorNotificationRuleDynamicRecipientsChannelType {
    SLACK,
    EMAIL,
    MICROSOFT_TEAMS,
    PAGERDUTY,
    SERVICENOW,
    ONCALL,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MonitorNotificationRuleDynamicRecipientsChannelType {
    fn to_string(&self) -> String {
        match self {
            Self::SLACK => String::from("slack"),
            Self::EMAIL => String::from("email"),
            Self::MICROSOFT_TEAMS => String::from("microsoft-teams"),
            Self::PAGERDUTY => String::from("pagerduty"),
            Self::SERVICENOW => String::from("servicenow"),
            Self::ONCALL => String::from("oncall"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MonitorNotificationRuleDynamicRecipientsChannelType {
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

impl<'de> Deserialize<'de> for MonitorNotificationRuleDynamicRecipientsChannelType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "slack" => Self::SLACK,
            "email" => Self::EMAIL,
            "microsoft-teams" => Self::MICROSOFT_TEAMS,
            "pagerduty" => Self::PAGERDUTY,
            "servicenow" => Self::SERVICENOW,
            "oncall" => Self::ONCALL,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
