// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A resource related to a rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RuleResponseIncludedItem {
    RuleIncludedScorecard(Box<crate::datadogV2::model::RuleIncludedScorecard>),
    ScorecardIncludedPolicyScope(Box<crate::datadogV2::model::ScorecardIncludedPolicyScope>),
    RuleIncludedPolicyScopeDiagnostics(
        Box<crate::datadogV2::model::RuleIncludedPolicyScopeDiagnostics>,
    ),
    RuleIncludedEntityScope(Box<crate::datadogV2::model::RuleIncludedEntityScope>),
    RuleIncludedTemplate(Box<crate::datadogV2::model::RuleIncludedTemplate>),
    RuleIncludedExecutionState(Box<crate::datadogV2::model::RuleIncludedExecutionState>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for RuleResponseIncludedItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::RuleIncludedScorecard>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::RuleIncludedScorecard(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ScorecardIncludedPolicyScope>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::ScorecardIncludedPolicyScope(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RuleIncludedPolicyScopeDiagnostics>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::RuleIncludedPolicyScopeDiagnostics(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RuleIncludedEntityScope>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::RuleIncludedEntityScope(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::RuleIncludedTemplate>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::RuleIncludedTemplate(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RuleIncludedExecutionState>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RuleResponseIncludedItem::RuleIncludedExecutionState(_v));
            }
        }

        return Ok(RuleResponseIncludedItem::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
