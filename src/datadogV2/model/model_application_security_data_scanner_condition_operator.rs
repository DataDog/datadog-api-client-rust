// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApplicationSecurityDataScannerConditionOperator {
    MATCH_REGEX,
    MATCH_REGEX_WITH_CHECKSUM,
    PHRASE_MATCH,
    EXACT_MATCH,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for ApplicationSecurityDataScannerConditionOperator {
    fn to_string(&self) -> String {
        match self {
            Self::MATCH_REGEX => String::from("match_regex"),
            Self::MATCH_REGEX_WITH_CHECKSUM => String::from("match_regex_with_checksum"),
            Self::PHRASE_MATCH => String::from("phrase_match"),
            Self::EXACT_MATCH => String::from("exact_match"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for ApplicationSecurityDataScannerConditionOperator {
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

impl<'de> Deserialize<'de> for ApplicationSecurityDataScannerConditionOperator {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "match_regex" => Self::MATCH_REGEX,
            "match_regex_with_checksum" => Self::MATCH_REGEX_WITH_CHECKSUM,
            "phrase_match" => Self::PHRASE_MATCH,
            "exact_match" => Self::EXACT_MATCH,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
