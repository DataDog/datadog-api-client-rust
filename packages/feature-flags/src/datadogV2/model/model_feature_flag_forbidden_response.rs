// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A permission error. A request that fails the route permission check returns error messages. A request that fails a feature flag permission check in the service returns JSON:API error objects.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FeatureFlagForbiddenResponse {
    FeatureFlagAPIErrorResponse(Box<crate::datadogV2::model::FeatureFlagAPIErrorResponse>),
    FeatureFlagJSONAPIErrorResponse(Box<crate::datadogV2::model::FeatureFlagJSONAPIErrorResponse>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for FeatureFlagForbiddenResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::FeatureFlagAPIErrorResponse>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FeatureFlagForbiddenResponse::FeatureFlagAPIErrorResponse(
                    _v,
                ));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::FeatureFlagJSONAPIErrorResponse>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(FeatureFlagForbiddenResponse::FeatureFlagJSONAPIErrorResponse(_v));
            }
        }

        return Ok(FeatureFlagForbiddenResponse::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
