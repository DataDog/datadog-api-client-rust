// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A resource related to an outcome.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OutcomesResponseIncludedResource {
    OutcomesResponseIncludedItem(Box<crate::datadogV2::model::OutcomesResponseIncludedItem>),
    OutcomeIncludedEntity(Box<crate::datadogV2::model::OutcomeIncludedEntity>),
    RuleIncludedScorecard(Box<crate::datadogV2::model::RuleIncludedScorecard>),
    RuleIncludedExecutionState(Box<crate::datadogV2::model::RuleIncludedExecutionState>),
    RuleIncludedEntityScope(Box<crate::datadogV2::model::RuleIncludedEntityScope>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for OutcomesResponseIncludedResource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::OutcomesResponseIncludedItem>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(OutcomesResponseIncludedResource::OutcomesResponseIncludedItem(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::OutcomeIncludedEntity>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(OutcomesResponseIncludedResource::OutcomeIncludedEntity(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::RuleIncludedScorecard>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(OutcomesResponseIncludedResource::RuleIncludedScorecard(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RuleIncludedExecutionState>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(OutcomesResponseIncludedResource::RuleIncludedExecutionState(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RuleIncludedEntityScope>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(OutcomesResponseIncludedResource::RuleIncludedEntityScope(
                    _v,
                ));
            }
        }

        return Ok(OutcomesResponseIncludedResource::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
