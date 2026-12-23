// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Attributes for creating feedback on a deployment gate evaluation or one of its rule evaluations.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum CreateDeploymentGateEvaluationFeedbackAttributes {
    CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes(
        Box<crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes>,
    ),
    CreateDeploymentGateEvaluationFeedbackWithLegacyAttributes(
        Box<crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackWithLegacyAttributes>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for CreateDeploymentGateEvaluationFeedbackAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes>>(value.clone()) {
			if !_v._unparsed {
                return Ok(CreateDeploymentGateEvaluationFeedbackAttributes::CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<
                crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackWithLegacyAttributes,
            >,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(CreateDeploymentGateEvaluationFeedbackAttributes::CreateDeploymentGateEvaluationFeedbackWithLegacyAttributes(_v));
            }
        }

        return Ok(
            CreateDeploymentGateEvaluationFeedbackAttributes::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
