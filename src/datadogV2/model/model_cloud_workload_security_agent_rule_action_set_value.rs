// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The value of the set action. An array of strings sets a list of values.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CloudWorkloadSecurityAgentRuleActionSetValue {
    String(String),
    I32(i32),
    Bool(bool),
    CloudWorkloadSecurityAgentRuleActionSetValueList(Vec<String>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CloudWorkloadSecurityAgentRuleActionSetValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<String>(value.clone()) {
            return Ok(CloudWorkloadSecurityAgentRuleActionSetValue::String(_v));
        }
        if let Ok(_v) = serde_json::from_value::<i32>(value.clone()) {
            return Ok(CloudWorkloadSecurityAgentRuleActionSetValue::I32(_v));
        }
        if let Ok(_v) = serde_json::from_value::<bool>(value.clone()) {
            return Ok(CloudWorkloadSecurityAgentRuleActionSetValue::Bool(_v));
        }
        if let Ok(_v) = serde_json::from_value::<Vec<String>>(value.clone()) {
            return Ok(CloudWorkloadSecurityAgentRuleActionSetValue::CloudWorkloadSecurityAgentRuleActionSetValueList(_v));
        }

        return Ok(
            CloudWorkloadSecurityAgentRuleActionSetValue::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
