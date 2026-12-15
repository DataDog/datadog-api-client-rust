// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Authentication configured on the Azure OpenAI integration account.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AzureOpenAIIntegrationAccountAuthenticationResponse {
    AzureOpenAIIntegrationAccountBearerTokenAuthResponse(
        Box<crate::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthResponse>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for AzureOpenAIIntegrationAccountAuthenticationResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::AzureOpenAIIntegrationAccountBearerTokenAuthResponse>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(AzureOpenAIIntegrationAccountAuthenticationResponse::AzureOpenAIIntegrationAccountBearerTokenAuthResponse(_v));
            }
        }

        return Ok(
            AzureOpenAIIntegrationAccountAuthenticationResponse::UnparsedObject(
                crate::datadog::UnparsedObject { value },
            ),
        );
    }
}
