// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A resource related to a campaign.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CampaignResponseIncludedItem {
    ScorecardIncludedPolicyScope(Box<crate::datadogV2::model::ScorecardIncludedPolicyScope>),
    CampaignIncludedScore(Box<crate::datadogV2::model::CampaignIncludedScore>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CampaignResponseIncludedItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ScorecardIncludedPolicyScope>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CampaignResponseIncludedItem::ScorecardIncludedPolicyScope(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::CampaignIncludedScore>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(CampaignResponseIncludedItem::CampaignIncludedScore(_v));
            }
        }

        return Ok(CampaignResponseIncludedItem::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
