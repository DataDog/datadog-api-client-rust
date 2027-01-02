// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Scatterplot Requests.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ScatterplotRequests {
    ScatterplotRequestsVariant1(Box<crate::datadogV1_20270101::model::ScatterplotRequestsVariant1>),
    ScatterplotRequestsTable(Box<crate::datadogV1_20270101::model::ScatterplotRequestsTable>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ScatterplotRequests {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterplotRequestsVariant1>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ScatterplotRequests::ScatterplotRequestsVariant1(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::ScatterplotRequestsTable>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ScatterplotRequests::ScatterplotRequestsTable(_v));
            }
        }

        return Ok(ScatterplotRequests::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
