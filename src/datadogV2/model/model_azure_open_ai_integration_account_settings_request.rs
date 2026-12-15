// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings for creating the Azure OpenAI integration account.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AzureOpenAIIntegrationAccountSettingsRequest {
    /// Name of the Azure OpenAI model deployment that Datadog calls for evaluations, as set when you deployed the model. The deployed model must support structured output.
    #[serde(rename = "deployment_id")]
    pub deployment_id: String,
    /// Azure OpenAI API version to use, as in the `api-version` query parameter of the deployment's Target URI. LLM Observability evaluations require structured output, which Azure OpenAI supports from API version `2024-08-01-preview`.
    #[serde(rename = "model_version")]
    pub model_version: String,
    /// Name of the Azure OpenAI resource, as in `<https://<resource-name>.openai.azure.com`.> Only letters, digits, and hyphens are allowed. Any other value is rejected with a `422` response.
    #[serde(rename = "resource_id")]
    pub resource_id: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AzureOpenAIIntegrationAccountSettingsRequest {
    pub fn new(
        deployment_id: String,
        model_version: String,
        resource_id: String,
    ) -> AzureOpenAIIntegrationAccountSettingsRequest {
        AzureOpenAIIntegrationAccountSettingsRequest {
            deployment_id,
            model_version,
            resource_id,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for AzureOpenAIIntegrationAccountSettingsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AzureOpenAIIntegrationAccountSettingsRequestVisitor;
        impl<'a> Visitor<'a> for AzureOpenAIIntegrationAccountSettingsRequestVisitor {
            type Value = AzureOpenAIIntegrationAccountSettingsRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut deployment_id: Option<String> = None;
                let mut model_version: Option<String> = None;
                let mut resource_id: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "deployment_id" => {
                            deployment_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_version" => {
                            model_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let deployment_id =
                    deployment_id.ok_or_else(|| M::Error::missing_field("deployment_id"))?;
                let model_version =
                    model_version.ok_or_else(|| M::Error::missing_field("model_version"))?;
                let resource_id =
                    resource_id.ok_or_else(|| M::Error::missing_field("resource_id"))?;

                let content = AzureOpenAIIntegrationAccountSettingsRequest {
                    deployment_id,
                    model_version,
                    resource_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AzureOpenAIIntegrationAccountSettingsRequestVisitor)
    }
}
