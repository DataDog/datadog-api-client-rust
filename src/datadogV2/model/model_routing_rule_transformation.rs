// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Defines a transformation applied to a Page by a routing rule.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RoutingRuleTransformation {
    RoutingRuleAddTagsTransformation(
        Box<crate::datadogV2::model::RoutingRuleAddTagsTransformation>,
    ),
    RoutingRuleLowercaseTransformation(
        Box<crate::datadogV2::model::RoutingRuleLowercaseTransformation>,
    ),
    RoutingRuleUppercaseTransformation(
        Box<crate::datadogV2::model::RoutingRuleUppercaseTransformation>,
    ),
    RoutingRulePrependTransformation(
        Box<crate::datadogV2::model::RoutingRulePrependTransformation>,
    ),
    RoutingRuleReplaceTransformation(
        Box<crate::datadogV2::model::RoutingRuleReplaceTransformation>,
    ),
    RoutingRuleAppendTransformation(Box<crate::datadogV2::model::RoutingRuleAppendTransformation>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for RoutingRuleTransformation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRuleAddTagsTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRuleAddTagsTransformation(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRuleLowercaseTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRuleLowercaseTransformation(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRuleUppercaseTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRuleUppercaseTransformation(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRulePrependTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRulePrependTransformation(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRuleReplaceTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRuleReplaceTransformation(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::RoutingRuleAppendTransformation>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(RoutingRuleTransformation::RoutingRuleAppendTransformation(
                    _v,
                ));
            }
        }

        return Ok(RoutingRuleTransformation::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
