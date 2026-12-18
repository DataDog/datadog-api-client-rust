// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Attributes for creating a holdout. `uses_datadog_feature_flags` defaults to `true` when omitted.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ExperimentsCreateHoldoutV2RequestDataAttributes {
    ExperimentsCreateManagedHoldoutV2RequestAttributes(
        Box<crate::datadogV2::model::ExperimentsCreateManagedHoldoutV2RequestAttributes>,
    ),
    ExperimentsCreateExternalHoldoutV2RequestAttributes(
        Box<crate::datadogV2::model::ExperimentsCreateExternalHoldoutV2RequestAttributes>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ExperimentsCreateHoldoutV2RequestDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ExperimentsCreateManagedHoldoutV2RequestAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ExperimentsCreateHoldoutV2RequestDataAttributes::ExperimentsCreateManagedHoldoutV2RequestAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ExperimentsCreateExternalHoldoutV2RequestAttributes>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ExperimentsCreateHoldoutV2RequestDataAttributes::ExperimentsCreateExternalHoldoutV2RequestAttributes(_v));
            }
        }

        return Ok(
            ExperimentsCreateHoldoutV2RequestDataAttributes::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
