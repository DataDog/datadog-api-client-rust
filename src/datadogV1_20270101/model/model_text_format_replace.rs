// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Text replacement rule for widget labels.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TextFormatReplace {
    TextFormatReplaceSubstring(Box<crate::datadogV1_20270101::model::TextFormatReplaceSubstring>),
    TextFormatReplaceAll(Box<crate::datadogV1_20270101::model::TextFormatReplaceAll>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TextFormatReplace {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextFormatReplaceSubstring>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextFormatReplace::TextFormatReplaceSubstring(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextFormatReplaceAll>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextFormatReplace::TextFormatReplaceAll(_v));
            }
        }

        return Ok(TextFormatReplace::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
