// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A literal value, string or number.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ApplicationSecurityWafCustomRuleOutputAttributeValue {
    String(String),
    F64(f64),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ApplicationSecurityWafCustomRuleOutputAttributeValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<String>(value.clone()) {
            return Ok(ApplicationSecurityWafCustomRuleOutputAttributeValue::String(_v));
        }
        if let Ok(_v) = serde_json::from_value::<f64>(value.clone()) {
            return Ok(ApplicationSecurityWafCustomRuleOutputAttributeValue::F64(
                _v,
            ));
        }

        return Ok(
            ApplicationSecurityWafCustomRuleOutputAttributeValue::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
