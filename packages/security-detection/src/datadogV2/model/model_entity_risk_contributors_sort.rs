// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EntityRiskContributorsSort {
    SCORE_IMPACT_ASCENDING,
    SCORE_IMPACT_DESCENDING,
    LAST_SEEN_AT_ASCENDING,
    LAST_SEEN_AT_DESCENDING,
    SEVERITY_ASCENDING,
    SEVERITY_DESCENDING,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for EntityRiskContributorsSort {
    fn to_string(&self) -> String {
        match self {
            Self::SCORE_IMPACT_ASCENDING => String::from("score_contribution.score_impact"),
            Self::SCORE_IMPACT_DESCENDING => String::from("-score_contribution.score_impact"),
            Self::LAST_SEEN_AT_ASCENDING => String::from("last_seen_at"),
            Self::LAST_SEEN_AT_DESCENDING => String::from("-last_seen_at"),
            Self::SEVERITY_ASCENDING => String::from("severity"),
            Self::SEVERITY_DESCENDING => String::from("-severity"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for EntityRiskContributorsSort {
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

impl<'de> Deserialize<'de> for EntityRiskContributorsSort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "score_contribution.score_impact" => Self::SCORE_IMPACT_ASCENDING,
            "-score_contribution.score_impact" => Self::SCORE_IMPACT_DESCENDING,
            "last_seen_at" => Self::LAST_SEEN_AT_ASCENDING,
            "-last_seen_at" => Self::LAST_SEEN_AT_DESCENDING,
            "severity" => Self::SEVERITY_ASCENDING,
            "-severity" => Self::SEVERITY_DESCENDING,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
