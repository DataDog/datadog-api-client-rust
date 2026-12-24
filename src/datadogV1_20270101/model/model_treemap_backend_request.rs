// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Treemap Backend Request.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum TreemapBackendRequest {
    TreemapBackendRequestFormula(
        Box<crate::datadogV1_20270101::model::TreemapBackendRequestFormula>,
    ),
    TreemapBackendRequestQ(Box<crate::datadogV1_20270101::model::TreemapBackendRequestQ>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for TreemapBackendRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TreemapBackendRequestFormula>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TreemapBackendRequest::TreemapBackendRequestFormula(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV1_20270101::model::TreemapBackendRequestQ>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(TreemapBackendRequest::TreemapBackendRequestQ(_v));
            }
        }

        return Ok(TreemapBackendRequest::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
