// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Funnel Widget Definition Requests Item.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FunnelWidgetDefinitionRequestsItem {
    LegacyFunnelRequest(Box<crate::datadogV1_20270101::model::LegacyFunnelRequest>),
    UserJourneyFunnelRequest(Box<crate::datadogV1_20270101::model::UserJourneyFunnelRequest>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for FunnelWidgetDefinitionRequestsItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LegacyFunnelRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FunnelWidgetDefinitionRequestsItem::LegacyFunnelRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::UserJourneyFunnelRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FunnelWidgetDefinitionRequestsItem::UserJourneyFunnelRequest(_v));
            }
        }

        return Ok(FunnelWidgetDefinitionRequestsItem::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
