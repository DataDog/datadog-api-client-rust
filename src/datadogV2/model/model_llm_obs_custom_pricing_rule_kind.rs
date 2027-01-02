// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LLMObsCustomPricingRuleKind {
    MULTIPLIER_FOR_MODEL,
    MULTIPLIER_FOR_PROVIDER,
    CUSTOM_CATALOG_RATES,
    CUSTOM_MODEL,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for LLMObsCustomPricingRuleKind {
    fn to_string(&self) -> String {
        match self {
            Self::MULTIPLIER_FOR_MODEL => String::from("multiplier_for_model"),
            Self::MULTIPLIER_FOR_PROVIDER => String::from("multiplier_for_provider"),
            Self::CUSTOM_CATALOG_RATES => String::from("custom_catalog_rates"),
            Self::CUSTOM_MODEL => String::from("custom_model"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for LLMObsCustomPricingRuleKind {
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

impl<'de> Deserialize<'de> for LLMObsCustomPricingRuleKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "multiplier_for_model" => Self::MULTIPLIER_FOR_MODEL,
            "multiplier_for_provider" => Self::MULTIPLIER_FOR_PROVIDER,
            "custom_catalog_rates" => Self::CUSTOM_CATALOG_RATES,
            "custom_model" => Self::CUSTOM_MODEL,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
