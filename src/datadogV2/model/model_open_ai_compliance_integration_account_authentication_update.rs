// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Authentication for updating the OpenAI Compliance integration account. Exactly one method is set.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum OpenAIComplianceIntegrationAccountAuthenticationUpdate {
    OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate(
        Box<crate::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for OpenAIComplianceIntegrationAccountAuthenticationUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(OpenAIComplianceIntegrationAccountAuthenticationUpdate::OpenAIComplianceIntegrationAccountBearerTokenAuthUpdate(_v));
            }
        }

        return Ok(
            OpenAIComplianceIntegrationAccountAuthenticationUpdate::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
