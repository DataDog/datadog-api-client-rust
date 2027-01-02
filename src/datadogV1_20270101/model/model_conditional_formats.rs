// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Conditional formatting rules: either a list of threshold rules or a single range formatting rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ConditionalFormats {
    ThresholdFormattingRuleList(Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>),
    RangeFormattingRuleList(Vec<crate::datadogV1_20270101::model::RangeFormattingRule>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ConditionalFormats {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
        >(value.clone())
        {
            return Ok(ConditionalFormats::ThresholdFormattingRuleList(_v));
        }
        if let Ok(_v) = serde_json::from_value::<
            Vec<crate::datadogV1_20270101::model::RangeFormattingRule>,
        >(value.clone())
        {
            return Ok(ConditionalFormats::RangeFormattingRuleList(_v));
        }

        return Ok(ConditionalFormats::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
