// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TimelineCellType {
    COMMENT,
    ATTRIBUTE_UPDATE,
    CASE_LIFECYCLE,
    CASE_CREATED,
    INTEGRATION,
    NOTEBOOK_ADDED,
    AUTO_CLOSED,
    PROJECT_UPDATED,
    EC_SIGNALS_DELETED,
    CUSTOM,
    RECOMMENDATION_ERROR_TRACKING_FIX,
    CASE_LINK_AFFECTED,
    CASE_MERGED,
    CUSTOM_ATTRIBUTE_UPDATED,
    ATTACHMENT,
    REVIEW_DECISIONS_REQUESTED,
    REVIEW_DECISION_RESOLVED,
    REVIEW_DELETED,
    REVIEW_UPDATED,
    AGENT_SESSION_STARTED,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for TimelineCellType {
    fn to_string(&self) -> String {
        match self {
            Self::COMMENT => String::from("COMMENT"),
            Self::ATTRIBUTE_UPDATE => String::from("ATTRIBUTE_UPDATE"),
            Self::CASE_LIFECYCLE => String::from("CASE_LIFECYCLE"),
            Self::CASE_CREATED => String::from("CASE_CREATED"),
            Self::INTEGRATION => String::from("INTEGRATION"),
            Self::NOTEBOOK_ADDED => String::from("NOTEBOOK_ADDED"),
            Self::AUTO_CLOSED => String::from("AUTO_CLOSED"),
            Self::PROJECT_UPDATED => String::from("PROJECT_UPDATED"),
            Self::EC_SIGNALS_DELETED => String::from("EC_SIGNALS_DELETED"),
            Self::CUSTOM => String::from("CUSTOM"),
            Self::RECOMMENDATION_ERROR_TRACKING_FIX => {
                String::from("RECOMMENDATION_ERROR_TRACKING_FIX")
            }
            Self::CASE_LINK_AFFECTED => String::from("CASE_LINK_AFFECTED"),
            Self::CASE_MERGED => String::from("CASE_MERGED"),
            Self::CUSTOM_ATTRIBUTE_UPDATED => String::from("CUSTOM_ATTRIBUTE_UPDATED"),
            Self::ATTACHMENT => String::from("ATTACHMENT"),
            Self::REVIEW_DECISIONS_REQUESTED => String::from("REVIEW_DECISIONS_REQUESTED"),
            Self::REVIEW_DECISION_RESOLVED => String::from("REVIEW_DECISION_RESOLVED"),
            Self::REVIEW_DELETED => String::from("REVIEW_DELETED"),
            Self::REVIEW_UPDATED => String::from("REVIEW_UPDATED"),
            Self::AGENT_SESSION_STARTED => String::from("AGENT_SESSION_STARTED"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for TimelineCellType {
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

impl<'de> Deserialize<'de> for TimelineCellType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "COMMENT" => Self::COMMENT,
            "ATTRIBUTE_UPDATE" => Self::ATTRIBUTE_UPDATE,
            "CASE_LIFECYCLE" => Self::CASE_LIFECYCLE,
            "CASE_CREATED" => Self::CASE_CREATED,
            "INTEGRATION" => Self::INTEGRATION,
            "NOTEBOOK_ADDED" => Self::NOTEBOOK_ADDED,
            "AUTO_CLOSED" => Self::AUTO_CLOSED,
            "PROJECT_UPDATED" => Self::PROJECT_UPDATED,
            "EC_SIGNALS_DELETED" => Self::EC_SIGNALS_DELETED,
            "CUSTOM" => Self::CUSTOM,
            "RECOMMENDATION_ERROR_TRACKING_FIX" => Self::RECOMMENDATION_ERROR_TRACKING_FIX,
            "CASE_LINK_AFFECTED" => Self::CASE_LINK_AFFECTED,
            "CASE_MERGED" => Self::CASE_MERGED,
            "CUSTOM_ATTRIBUTE_UPDATED" => Self::CUSTOM_ATTRIBUTE_UPDATED,
            "ATTACHMENT" => Self::ATTACHMENT,
            "REVIEW_DECISIONS_REQUESTED" => Self::REVIEW_DECISIONS_REQUESTED,
            "REVIEW_DECISION_RESOLVED" => Self::REVIEW_DECISION_RESOLVED,
            "REVIEW_DELETED" => Self::REVIEW_DELETED,
            "REVIEW_UPDATED" => Self::REVIEW_UPDATED,
            "AGENT_SESSION_STARTED" => Self::AGENT_SESSION_STARTED,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
