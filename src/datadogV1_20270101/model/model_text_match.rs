// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Text Match.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TextMatch {
    TextMatchIs(Box<crate::datadogV1_20270101::model::TextMatchIs>),
    TextMatchIsNot(Box<crate::datadogV1_20270101::model::TextMatchIsNot>),
    TextMatchContains(Box<crate::datadogV1_20270101::model::TextMatchContains>),
    TextMatchDoesNotContain(Box<crate::datadogV1_20270101::model::TextMatchDoesNotContain>),
    TextMatchStartsWith(Box<crate::datadogV1_20270101::model::TextMatchStartsWith>),
    TextMatchEndsWith(Box<crate::datadogV1_20270101::model::TextMatchEndsWith>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TextMatch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV1_20270101::model::TextMatchIs>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchIs(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextMatchIsNot>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchIsNot(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextMatchContains>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchContains(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextMatchDoesNotContain>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchDoesNotContain(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextMatchStartsWith>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchStartsWith(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TextMatchEndsWith>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TextMatch::TextMatchEndsWith(_v));
            }
        }

        return Ok(TextMatch::UnparsedObject(crate::datadog::UnparsedObject {
            value,
        }));
    }
}
