// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// The legacy funnel is still used by RUM Funnel users, but no further feature updates will be made to it.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum LegacyFunnelQuery {
    LegacyProductAnalyticsFunnelQuery(
        Box<crate::datadogV1_20270101::model::LegacyProductAnalyticsFunnelQuery>,
    ),
    LegacyRumFunnelQuery(Box<crate::datadogV1_20270101::model::LegacyRumFunnelQuery>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for LegacyFunnelQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LegacyProductAnalyticsFunnelQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(LegacyFunnelQuery::LegacyProductAnalyticsFunnelQuery(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::LegacyRumFunnelQuery>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(LegacyFunnelQuery::LegacyRumFunnelQuery(_v));
            }
        }

        return Ok(LegacyFunnelQuery::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
