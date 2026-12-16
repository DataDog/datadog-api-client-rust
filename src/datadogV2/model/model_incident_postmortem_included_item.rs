// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A resource related to an incident postmortem.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum IncidentPostmortemIncludedItem {
    IncidentUserData(Box<crate::datadogV2::model::IncidentUserData>),
    IncidentResponderDataResponse(Box<crate::datadogV2::model::IncidentResponderDataResponse>),
    IncidentResponseData(Box<crate::datadogV2::model::IncidentResponseData>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for IncidentPostmortemIncludedItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::IncidentUserData>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(IncidentPostmortemIncludedItem::IncidentUserData(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::IncidentResponderDataResponse>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(IncidentPostmortemIncludedItem::IncidentResponderDataResponse(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::IncidentResponseData>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(IncidentPostmortemIncludedItem::IncidentResponseData(_v));
            }
        }

        return Ok(IncidentPostmortemIncludedItem::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
