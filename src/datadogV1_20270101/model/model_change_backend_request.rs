// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Change Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ChangeBackendRequest {
    ChangeBackendRequestFormula(Box<crate::datadogV1_20270101::model::ChangeBackendRequestFormula>),
    ChangeBackendRequestQ(Box<crate::datadogV1_20270101::model::ChangeBackendRequestQ>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ChangeBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeBackendRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ChangeBackendRequest::ChangeBackendRequestFormula(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ChangeBackendRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ChangeBackendRequest::ChangeBackendRequestQ(_v));
            }
        }

        return Ok(ChangeBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
