// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The routing configuration for the notification rule: either manual routing with the targets to notify, or dynamic routing with a fallback target.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FindingNotificationRuleRouting {
    FindingNotificationRuleManualRouting(
        Box<crate::datadogV2::model::FindingNotificationRuleManualRouting>,
    ),
    FindingNotificationRuleDynamicRouting(
        Box<crate::datadogV2::model::FindingNotificationRuleDynamicRouting>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for FindingNotificationRuleRouting {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::FindingNotificationRuleManualRouting>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    FindingNotificationRuleRouting::FindingNotificationRuleManualRouting(_v),
                );
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::FindingNotificationRuleDynamicRouting>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(
                    FindingNotificationRuleRouting::FindingNotificationRuleDynamicRouting(_v),
                );
            }
        }

        return Ok(FindingNotificationRuleRouting::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
