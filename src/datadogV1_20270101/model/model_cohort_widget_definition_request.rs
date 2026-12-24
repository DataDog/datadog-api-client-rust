// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Single-element list containing a cohort or retention grid request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CohortWidgetDefinitionRequest {
    CohortRequest(Box<crate::datadogV1_20270101::model::CohortRequest>),
    BackendRetentionGridRequest(Box<crate::datadogV1_20270101::model::BackendRetentionGridRequest>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CohortWidgetDefinitionRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV1_20270101::model::CohortRequest>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(CohortWidgetDefinitionRequest::CohortRequest(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::BackendRetentionGridRequest>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CohortWidgetDefinitionRequest::BackendRetentionGridRequest(
                    _v,
                ));
            }
        }

        return Ok(CohortWidgetDefinitionRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
